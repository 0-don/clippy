//! cargo run --release -p ocr --example compare -- <os|paddle|both> <models dir> <lang>:<image>...
//! Prints each engine's text per image and the process's peak memory at the end.

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args[1].as_str();
    let models = PathBuf::from(&args[2]);
    for spec in &args[3..] {
        let (language, path) = spec.split_once(':').expect("lang:path");
        let image = std::fs::read(path).expect("read image");
        let name = std::path::Path::new(path).file_name().unwrap().to_string_lossy();
        println!("{language} {name}");

        if mode != "paddle" {
            let start = Instant::now();
            let text = match ocr::native(&image, language) {
                Ok(text) => text.unwrap_or_default().replace('\n', " | "),
                Err(_) => "(no OS engine for this language)".into(),
            };
            println!("  os     {:>5} ms  {text}", start.elapsed().as_millis());
        }
        if mode != "os" {
            let start = Instant::now();
            let text = ocr::paddle::recognize(&image, language, &models)
                .unwrap_or_default()
                .replace('\n', " | ");
            println!("  paddle {:>5} ms  {text}", start.elapsed().as_millis());
        }
    }
    println!("PEAK {mode} {} MiB", peak_mib());
}

#[cfg(unix)]
fn peak_mib() -> u64 {
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    let max = usage.ru_maxrss as u64;
    // Linux reports KiB, macOS bytes.
    if cfg!(target_os = "macos") { max / 1024 / 1024 } else { max / 1024 }
}

#[cfg(windows)]
fn peak_mib() -> u64 {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut counters = PROCESS_MEMORY_COUNTERS::default();
    let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size).ok() };
    counters.PeakWorkingSetSize as u64 / 1024 / 1024
}
