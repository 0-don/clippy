use crate::Unavailable;
use image::imageops::FilterType;
use windows::core::HSTRING;
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;

// Windows names Chinese OCR packs by script.
fn language_tag(language: &str) -> &str {
    match language {
        "zh" => "zh-Hans",
        other => other,
    }
}

// One engine reads one language, and only if its OCR pack is installed.
fn engine(language: &str) -> Option<OcrEngine> {
    let language = Language::CreateLanguage(&HSTRING::from(language_tag(language))).ok()?;
    if !OcrEngine::IsLanguageSupported(&language).ok()? {
        return None;
    }
    OcrEngine::TryCreateFromLanguage(&language).ok()
}

pub fn recognize(image: &[u8], language: &str) -> Result<Option<String>, Unavailable> {
    let engine = engine(language).ok_or(Unavailable)?;
    run(&engine, image).map_err(|e| {
        log::warn!("OCR: Windows OCR failed: {e}");
        Unavailable
    })
}

fn run(engine: &OcrEngine, image: &[u8]) -> windows::core::Result<Option<String>> {
    let Ok(image) = image::load_from_memory(image) else {
        return Ok(None);
    };
    let max = OcrEngine::MaxImageDimension()?;
    let image = if image.width() > max || image.height() > max {
        image.resize(max, max, FilterType::Triangle)
    } else {
        image
    };

    let mut pixels = image.to_rgba8();
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    let writer = DataWriter::new()?;
    writer.WriteBytes(pixels.as_raw())?;
    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
        &writer.DetachBuffer()?,
        BitmapPixelFormat::Bgra8,
        pixels.width() as i32,
        pixels.height() as i32,
    )?;

    let result = engine.RecognizeAsync(&bitmap)?.join()?;
    let lines: Vec<String> = result
        .Lines()?
        .into_iter()
        .filter_map(|line| line.Text().ok())
        .map(|text| text.to_string_lossy())
        .filter(|text| !text.trim().is_empty())
        .collect();
    Ok((!lines.is_empty()).then(|| lines.join("\n")))
}
