//! Text in copied images. The OS engine reads it on Windows and macOS; PP-OCRv6
//! runs on Linux and wherever the OS has no engine for the language.

pub mod paddle;
#[cfg(target_os = "macos")]
mod vision;
#[cfg(windows)]
mod win;

use std::path::Path;

/// The OS has no OCR engine for this language, or none at all.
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
    #[cfg(target_os = "macos")]
    return vision::recognize(image, language);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (image, language);
        Err(Unavailable)
    }
}
