use crate::prelude::*;
use crate::tao::global::get_app;
use ocr_rs::{DetOnlyEngine, OcrEngine, RecOnlyEngine};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::Manager;

// The models hold hundreds of MB of inference buffers, so they are only kept
// while images keep arriving. Reloading them takes well under a second.
const IDLE_RELEASE: Duration = Duration::from_secs(60);

// Same cut as OcrEngine::recognize applies to every line.
const MIN_LINE_CONFIDENCE: f32 = 0.5;

// One detector shared by all scripts: MNN keeps a detector's buffers sized for the
// largest image it saw, so a detector per script held gigabytes.
struct OcrModels {
    det: DetOnlyEngine,
    recs: Vec<RecOnlyEngine>,
}

static OCR_MODELS: Mutex<Option<OcrModels>> = Mutex::new(None);
static OCR_RUNS: AtomicU64 = AtomicU64::new(0);

fn release_when_idle() {
    let run = OCR_RUNS.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        std::thread::sleep(IDLE_RELEASE);
        if OCR_RUNS.load(Ordering::SeqCst) == run {
            if let Ok(mut models) = OCR_MODELS.lock() {
                *models = None;
            }
            // glibc keeps freed memory in per-thread arenas instead of returning it.
            #[cfg(all(target_os = "linux", target_env = "gnu"))]
            unsafe {
                libc::malloc_trim(0);
            }
        }
    });
}

fn models_dir() -> PathBuf {
    get_app()
        .path()
        .resource_dir()
        .expect("Failed to get resource dir")
        .join("models")
}

fn init_models() -> Option<OcrModels> {
    let dir = models_dir();
    let det = match OcrEngine::det_only(dir.join("PP-OCRv5_mobile_det.mnn"), None) {
        Ok(det) => det,
        Err(e) => {
            printlog!("OCR: failed to load detection model: {:?}", e);
            return None;
        }
    };

    let models: Vec<(&str, &str, &str)> = vec![
        (
            "default",
            "PP-OCRv5_mobile_rec.mnn",
            "ppocr_keys_v5.txt",
        ),
        (
            "english",
            "en_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_en.txt",
        ),
        (
            "latin",
            "latin_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_latin.txt",
        ),
        (
            "cyrillic",
            "cyrillic_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_cyrillic.txt",
        ),
        (
            "eslav",
            "eslav_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_eslav.txt",
        ),
        (
            "korean",
            "korean_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_korean.txt",
        ),
        (
            "arabic",
            "arabic_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_arabic.txt",
        ),
        (
            "devanagari",
            "devanagari_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_devanagari.txt",
        ),
        (
            "thai",
            "th_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_th.txt",
        ),
        (
            "greek",
            "el_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_el.txt",
        ),
        (
            "tamil",
            "ta_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_ta.txt",
        ),
        (
            "telugu",
            "te_PP-OCRv5_mobile_rec_infer.mnn",
            "ppocr_keys_te.txt",
        ),
    ];

    let mut recs = Vec::new();

    for (name, rec_file, charset_file) in models {
        let rec_path = dir.join(rec_file);
        let charset_path = dir.join(charset_file);

        if !rec_path.exists() || !charset_path.exists() {
            printlog!("OCR model files missing for {}, skipping", name);
            continue;
        }

        match OcrEngine::rec_only(rec_path, charset_path, None) {
            Ok(rec) => recs.push(rec),
            Err(e) => {
                printlog!("OCR: failed to load {} model: {:?}", name, e);
            }
        }
    }

    printlog!("OCR: loaded {} models", recs.len());
    (!recs.is_empty()).then_some(OcrModels { det, recs })
}

pub fn extract_text_from_image(img_bytes: &[u8]) -> Option<String> {
    let image = image::load_from_memory(img_bytes).ok()?;

    let mut guard = OCR_MODELS.lock().ok()?;
    if guard.is_none() {
        *guard = init_models();
    }
    let models = guard.as_ref()?;
    release_when_idle();

    let lines: Vec<_> = models
        .det
        .detect_and_crop(&image)
        .ok()?
        .into_iter()
        .map(|(line, _)| line)
        .collect();
    if lines.is_empty() {
        return None;
    }

    let mut best_text = String::new();
    let mut best_confidence: f32 = 0.0;

    for rec in &models.recs {
        if let Ok(results) = rec.recognize_batch(&lines) {
            let results: Vec<_> = results
                .into_iter()
                .filter(|r| !r.text.is_empty() && r.confidence >= MIN_LINE_CONFIDENCE)
                .collect();

            let total_confidence: f32 = if results.is_empty() {
                0.0
            } else {
                results.iter().map(|r| r.confidence).sum::<f32>() / results.len() as f32
            };

            let text: String = results
                .iter()
                .map(|r| r.text.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join("\n");

            if !text.is_empty() && total_confidence > best_confidence {
                best_confidence = total_confidence;
                best_text = text;
            }
        }
    }

    if best_text.is_empty() {
        None
    } else {
        printlog!("OCR: {} chars, {:.0}% confidence", best_text.len(), best_confidence * 100.0);
        Some(best_text)
    }
}
