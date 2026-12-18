// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Before any thread exists. glibc otherwise keeps up to 8 arenas per core
    // and raises the mmap threshold after the first big free, so freed OCR and
    // image buffers stayed resident (34 x 64 MiB arenas after a day).
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 2);
        libc::mallopt(libc::M_MMAP_THRESHOLD, 128 * 1024);
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(code) = tauri_app_lib::cli::run_client(&args) {
        std::process::exit(code);
    }
    app()
}

#[tokio::main]
async fn app() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(debug_assertions)]
    dotenvy::dotenv().ok();

    // Make WebView2 composite with a transparent background so the native window
    // glass (Mica/Acrylic) shows through. Recent WebView2 runtimes paint an opaque
    // backdrop over a transparent window unless this is set, which hides the blur.
    // Must be set before WebView2 initializes (i.e. before the window is created).
    // Value is AARRGGBB; alpha MUST be 00 (transparent) or FF (opaque) — other
    // values fail. "00000000" = fully transparent.
    #[cfg(windows)]
    std::env::set_var("WEBVIEW2_DEFAULT_BACKGROUND_COLOR", "00000000");

    #[cfg(target_os = "linux")]
    {
        // See: https://github.com/spacedriveapp/spacedrive/issues/1512#issuecomment-1758550164
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");

        // GNOME does not support SNI tray icons or Wayland data-control protocol.
        // Force X11 backend via XWayland so tray and clipboard work correctly.
        // Other compositors (KDE, wlroots) support both natively on Wayland.
        // See: https://github.com/tauri-apps/tauri/issues/14234
        let is_gnome = std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .to_uppercase()
            .contains("GNOME");
        if is_gnome && std::env::var("WAYLAND_DISPLAY").is_ok() {
            std::env::set_var("GDK_BACKEND", "x11");
        }
    }

    tauri::async_runtime::set(tokio::runtime::Handle::current());

    tauri_app_lib::run();

    Ok(())
}
