//! cargo run --release -p ocr --example compare -- <models dir> <lang>:<image>...
//! Prints the OS engine and PP-OCR result for every image.

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let models = PathBuf::from(&args[1]);
    for spec in &args[2..] {
        let (language, path) = spec.split_once(':').expect("lang:path");
        let image = std::fs::read(path).expect("read image");
        let name = std::path::Path::new(path).file_name().unwrap().to_string_lossy();

        let start = Instant::now();
        let native = match ocr::native(&image, language) {
            Ok(text) => text.unwrap_or_default().replace('\n', " | "),
            Err(_) => "(no OS engine for this language)".into(),
        };
        let native_ms = start.elapsed().as_millis();

        let start = Instant::now();
        let paddle = ocr::paddle::recognize(&image, language, &models)
            .unwrap_or_default()
            .replace('\n', " | ");
        let paddle_ms = start.elapsed().as_millis();

        println!("{language} {name}");
        println!("  os     {native_ms:>5} ms  {native}");
        println!("  paddle {paddle_ms:>5} ms  {paddle}");
    }
}
