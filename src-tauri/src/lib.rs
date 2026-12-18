mod app;
pub mod cli;
mod clipboard;
mod crypto;
mod custom_command;
pub mod error;
mod hotkeys;
mod p2p;
mod paste;
mod prelude;
mod settings;
mod setup;
mod sync;
mod updater;
mod window;
use tauri_plugin_autostart::MacosLauncher;

/// On the Windows GUI release (`windows_subsystem="windows"`) the process starts
/// with no console, so stdout/stderr go nowhere. If the app was launched FROM a
/// terminal, attach to that parent console so our logs become visible there.
/// When double-clicked there is no parent console and this is a harmless no-op.
/// Returns true if a console is attached (i.e. it's safe to add a Stdout target).
#[cfg(windows)]
fn attach_parent_console() -> bool {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    // AttachConsole returns 0 (FALSE) when there is no parent console to attach to.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) != 0 }
}

#[cfg(not(windows))]
fn attach_parent_console() -> bool {
    // Other platforms keep their stdout when launched from a terminal.
    true
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Route panics through `log` so tauri-plugin-log writes them to the file too.
    // Without this, panics only hit stderr, which the Windows GUI release discards.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("panic: {}", info);
        default_hook(info);
    }));

    // Decide whether stdout logging is safe. A console exists when running a debug
    // build, on non-Windows, or when a Windows GUI release was launched from a
    // terminal (attach_parent_console succeeds). Without a console, adding the
    // plugin's Stdout target aborts logger init and the app exits instantly.
    let has_console = cfg!(debug_assertions) || attach_parent_console();

    // clear_targets() is required: the plugin enables a Stdout target BY DEFAULT,
    // which is unsafe on a console-less Windows GUI release. We start from a clean
    // slate with the file target, then add Stdout only when a console is present.
    //
    // Retention: the file target appends across restarts (default), so history
    // survives. It rolls to a timestamped archive when it passes max_file_size, and
    // KeepSome keeps the most recent archives (~a month of crash history) instead of
    // discarding them, then prunes older ones so the dir doesn't grow unbounded.
    let mut log_builder = tauri_plugin_log::Builder::new()
        .clear_targets()
        .level(log::LevelFilter::Info)
        // zbus logs every incoming D-Bus method call at info, and the tray is
        // polled constantly, which buries everything else.
        .level_for("zbus", log::LevelFilter::Warn)
        // iroh logs every sent packet, filling a 10 MB file every few hours.
        .level_for("iroh", log::LevelFilter::Warn)
        .level_for("tracing::span", log::LevelFilter::Warn)
        .max_file_size(10 * 1024 * 1024) // 10 MB per file before it rolls
        .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(30))
        .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
        .target(tauri_plugin_log::Target::new(
            tauri_plugin_log::TargetKind::LogDir {
                file_name: Some("clippy".to_string()),
            },
        ));
    if has_console {
        log_builder = log_builder.target(tauri_plugin_log::Target::new(
            tauri_plugin_log::TargetKind::Stdout,
        ));
    }

    let mut builder = tauri::Builder::default()
        .plugin(log_builder.build())
        .plugin(tauri_plugin_clipboard::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ));

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|_app, _argv, _cwd| {}));
    }

    builder
        .setup(setup::setup)
        .invoke_handler(tauri::generate_handler![
            clipboard::commands::get_clipboards,
            clipboard::commands::search_clipboards,
            clipboard::commands::delete_clipboard,
            clipboard::commands::star_clipboard,
            clipboard::commands::rename_clipboard,
            clipboard::commands::get_clipboard,
            clipboard::commands::update_clipboard_content,
            clipboard::commands::copy_clipboard,
            clipboard::commands::clear_clipboards,
            clipboard::commands::save_clipboard_image,
            //
            hotkeys::commands::get_hotkeys,
            hotkeys::commands::update_hotkey,
            hotkeys::commands::reset_hotkey,
            hotkeys::commands::stop_hotkeys,
            hotkeys::commands::get_keyboard_layout,
            //
            settings::commands::get_settings,
            settings::commands::update_settings,
            settings::commands::change_settings_text_matchers,
            settings::commands::toggle_autostart,
            settings::commands::change_clipboard_db_location,
            settings::commands::reset_clipboard_db_location,
            settings::commands::get_os,
            //
            custom_command::commands::change_settings_commands,
            custom_command::commands::run_custom_command,
            //
            window::commands::open_new_window,
            window::commands::open_browser_url,
            window::commands::exit_app,
            window::commands::get_app_version,
            updater::check_update,
            updater::install_update,
            window::commands::get_db_info,
            window::commands::get_db_path,
            window::commands::get_config_path,
            window::commands::open_folder,
            //
            sync::commands::sync_authenticate_toggle,
            sync::commands::sync_limit_change,
            sync::commands::sync_status,
            sync::commands::get_devices,
            sync::commands::sync_disconnect,
            sync::commands::sync_reconnect,
            //
            //
            crypto::commands::enable_encryption,
            crypto::commands::disable_encryption,
            crypto::commands::disable_encryption_stream,
            crypto::commands::password_unlock,
            crypto::commands::password_unlock_stream,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
