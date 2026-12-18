use crate::app::config::setup_config;
use crate::app::db::init_db;
use crate::app::global::set_app;
use crate::cli::server::setup_cli_server;
use crate::clipboard::cache::ClipboardCache;
use crate::clipboard::listener::setup_clipboard_listener;
use crate::crypto::cipher::init_encryption_password_lock;
use crate::hotkeys::events::setup_hotkey_listener;
use crate::hotkeys::state::HotkeyState;
use crate::p2p::setup_p2p;
use crate::settings::service::{autostart, setup_settings};
use crate::sync::service::setup_sync_interval;
use crate::updater::setup_updater;
use crate::window::events::setup_window_event_listener;
use crate::window::service::setup_window;
use crate::window::tray::setup_system_tray;

use tauri::Manager;

pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error + 'static>> {
    set_app(app.handle().clone());
    app.manage(HotkeyState::default());
    app.manage(ClipboardCache::default());
    #[cfg(target_os = "linux")]
    std::env::set_var("GLOBAL_HOTKEY_APP_ID", "clippy");
    setup_config();

    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(init_db())
            .expect("Failed to initialize database");
    });

    setup_settings();
    autostart();
    setup_window();
    // Cinnamon and others ship no StatusNotifierWatcher; the hotkey still opens the window.
    if let Err(e) = setup_system_tray() {
        eprintln!("Failed to setup system tray: {}", e);
    }

    setup_clipboard_listener();
    setup_hotkey_listener();
    setup_window_event_listener();
    setup_sync_interval();
    setup_p2p();
    setup_cli_server();
    setup_updater();

    init_encryption_password_lock();

    Ok(())
}
