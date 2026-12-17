use super::tray::setup_system_tray;
use crate::cli::server::setup_cli_server;
use crate::{
    events::{
        clipboard_events::setup_clipboard_listener, hotkey_events::setup_hotkey_listener,
        window_events::setup_window_event_listener,
    },
    service::{
        cipher::init_encryption_password_lock,
        p2p::setup_p2p,
        settings::{autostart, setup_settings},
        sync::setup_sync_interval,
        window::setup_window,
    },
    tao::{config::setup_config, connection::init_db, tao_constants::setup_globals},
};

pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error + 'static>> {
    setup_globals(app);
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

    init_encryption_password_lock();

    Ok(())
}
