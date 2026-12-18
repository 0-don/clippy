use ocr_rs::{DetOnlyEngine, OcrEngine, RecOnlyEngine};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

// The models hold hundreds of MB of inference buffers, so they are only kept
// while images keep arriving. Reloading them takes well under a second.
const IDLE_RELEASE: Duration = Duration::from_secs(60);

// Same cut as OcrEngine::recognize applies to every line.
const MIN_LINE_CONFIDENCE: f32 = 0.5;

struct Models {
    language: String,
    det: DetOnlyEngine,
    recs: Vec<RecOnlyEngine>,
}

static MODELS: Mutex<Option<Models>> = Mutex::new(None);
static RUNS: AtomicU64 = AtomicU64::new(0);

fn release_when_idle() {
    let run = RUNS.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        std::thread::sleep(IDLE_RELEASE);
        if RUNS.load(Ordering::SeqCst) == run {
            if let Ok(mut models) = MODELS.lock() {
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

/// PP-OCRv6 tiny reads Chinese and 46 Latin-script languages in one model; Japanese
/// needs the small tier and other scripts add their PP-OCRv5 model next to it.
fn recognizers(language: &str) -> Vec<(&'static str, &'static str)> {
    let primary = if language == "ja" {
        ("PP-OCRv6_small_rec.mnn", "ppocr_keys_v6_small.txt")
    } else {
        ("PP-OCRv6_tiny_rec.mnn", "ppocr_keys_v6_tiny.txt")
    };
    let script = match language {
        "ru" => Some(("cyrillic_PP-OCRv5_mobile_rec_infer.mnn", "ppocr_keys_cyrillic.txt")),
        "ar" | "ur" => Some(("arabic_PP-OCRv5_mobile_rec_infer.mnn", "ppocr_keys_arabic.txt")),
        "hi" => Some(("devanagari_PP-OCRv5_mobile_rec_infer.mnn", "ppocr_keys_devanagari.txt")),
        "ko" => Some(("korean_PP-OCRv5_mobile_rec_infer.mnn", "ppocr_keys_korean.txt")),
        "th" => Some(("th_PP-OCRv5_mobile_rec_infer.mnn", "ppocr_keys_th.txt")),
        _ => None,
    };
    std::iter::once(primary).chain(script).collect()
}

fn load(language: &str, dir: &Path) -> Option<Models> {
    let det = OcrEngine::det_only(dir.join("PP-OCRv6_tiny_det.mnn"), None)
        .inspect_err(|e| log::warn!("OCR: failed to load detection model: {e:?}"))
        .ok()?;
    let recs: Vec<_> = recognizers(language)
        .into_iter()
        .filter_map(|(rec, keys)| {
            OcrEngine::rec_only(dir.join(rec), dir.join(keys), None)
                .inspect_err(|e| log::warn!("OCR: failed to load {rec}: {e:?}"))
                .ok()
        })
        .collect();
    log::info!("OCR: loaded {} models for {language}", recs.len());
    (!recs.is_empty()).then(|| Models {
        language: language.to_string(),
        det,
        recs,
    })
}

pub fn recognize(image: &[u8], language: &str, dir: &Path) -> Option<String> {
    let image = image::load_from_memory(image).ok()?;

    let mut guard = MODELS.lock().ok()?;
    if guard.as_ref().is_none_or(|models| models.language != language) {
        *guard = load(language, dir);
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

    // Scored by recognised characters, not average confidence: a model that reads
    // only the digits of a line is very sure of them and used to win.
    let mut best_text = String::new();
    let mut best_score: f32 = 0.0;

    for rec in &models.recs {
        let Ok(results) = rec.recognize_batch(&lines) else {
            continue;
        };
        let lines: Vec<_> = results
            .into_iter()
            .filter(|r| r.confidence >= MIN_LINE_CONFIDENCE)
            .map(|r| (r.text.trim().to_string(), r.confidence))
            .filter(|(text, _)| !text.is_empty())
            .collect();
        let score: f32 = lines
            .iter()
            .map(|(text, confidence)| confidence * text.chars().count() as f32)
            .sum();
        if score > best_score {
            best_score = score;
            best_text = lines
                .into_iter()
                .map(|(text, _)| text)
                .collect::<Vec<_>>()
                .join("\n");
        }
    }

    (!best_text.is_empty()).then_some(best_text)
}
