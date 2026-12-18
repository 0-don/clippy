//! Text in copied images. Windows OCR reads it when the language pack is installed
//! (31 MiB peak against 223 for PP-OCR); PP-OCRv6 runs everywhere else. macOS
//! Vision was measured at 955 MiB peak and five times slower, so it is not used.

pub mod paddle;
#[cfg(windows)]
mod win;

use std::path::Path;

/// Windows has no OCR pack for this language, or the platform has no OS engine.
#[derive(Debug)]
pub struct Unavailable;

/// `language` is the app's ISO 639-1 code, `models` the PP-OCR model directory.
pub fn recognize(image: &[u8], language: &str, models: &Path) -> Option<String> {
    match native(image, language) {
        Ok(text) => text,
        Err(Unavailable) => paddle::recognize(image, language, models),
    }
}

pub fn native(image: &[u8], language: &str) -> Result<Option<String>, Unavailable> {
    #[cfg(windows)]
    return win::recognize(image, language);
    #[cfg(not(windows))]
    {
        let _ = (image, language);
        Err(Unavailable)
    }
}
