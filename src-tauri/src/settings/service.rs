use crate::app::db::db;
use crate::app::global::get_app;
use crate::clipboard::service::get_last_clipboard_db;
use crate::crypto::cipher::{
    clear_encryption_key, init_password_lock_event, is_encryption_key_set,
};
use crate::crypto::decrypt::decrypt_all_clipboards;
use crate::error::AppError;
use crate::hotkeys::manager::reload_global_hotkeys;
use crate::prelude::*;
use crate::sync::service::upsert_settings_sync;
use crate::window::service::{get_monitor_scale_factor, refresh_window_titles};
use crate::window::tray::refresh_tray_menu;
use common::io::language::get_system_language;
use common::types::enums::{ListenEvent, PasswordAction};
use common::types::types::{CustomCommand, TextMatcher};
use entity::settings;
use sea_orm::{ActiveModelTrait, EntityTrait};
use serde_json::json;
use std::collections::HashMap;
#[cfg(target_os = "linux")]
use std::path::Path;
use std::sync::Mutex;
use tauri::Manager;
use tauri::{Emitter, EventTarget};
use tauri_plugin_autostart::AutoLaunchManager;

/// Applies the startup setting to the OS. Runs on every launch, not only on toggle:
/// re-enabling rewrites the entry with the current executable, so a moved or
/// updated binary keeps starting.
pub fn autostart() {
    // A dev build would point the user's real login entry at target/debug.
    if cfg!(debug_assertions) {
        return;
    }
    tauri::async_runtime::spawn(async {
        let manager = get_app().state::<AutoLaunchManager>();
        let result = if get_global_settings().startup {
            // auto-launch creates only the last path component, failing without ~/.config.
            #[cfg(target_os = "linux")]
            if let Some(home) = std::env::var_os("HOME") {
                let _ = std::fs::create_dir_all(Path::new(&home).join(".config/autostart"));
            }
            manager.enable()
        } else if manager.is_enabled().unwrap_or(false) {
            manager.disable()
        } else {
            Ok(())
        };
        if let Err(e) = result {
            printlog!("Failed to apply autostart setting: {:?}", e);
        }
    });
}

pub async fn get_settings_db() -> Result<settings::Model, DbErr> {
    let db = db();

    let settings = settings::Entity::find_by_id(1)
        .one(db)
        .await?
        .expect("Settings not found");

    set_global_settings(settings.clone());

    Ok(settings)
}

pub async fn update_settings_db(settings: settings::Model) -> Result<settings::Model, AppError> {
    let db = db();

    // Re-apply the native window effect only on a glass toggle. The tint/opacity is
    // done in CSS (it layers over the native blur — see styles.css/window.rs), so the
    // tint slider needs no native re-apply; the native acrylic is just the blur body.
    let glass_changed = get_global_settings().glass != settings.glass;
    let glass = settings.glass;

    let active_model: settings::ActiveModel = settings.into();

    let settings = settings::Entity::update(active_model.reset_all())
        .exec(db)
        .await?;

    set_global_settings(settings.clone());

    if glass_changed {
        // Update the main window, and the Settings window too if it's open.
        crate::window::service::apply_window_effect(glass);
        #[cfg(any(windows, target_os = "macos"))]
        {
            use common::types::enums::WebWindow;
            use tauri::Manager;
            if let Some(settings_window) = crate::app::global::get_app()
                .get_webview_window(WebWindow::Settings.to_string().as_str())
            {
                crate::window::service::apply_window_effect_to(settings_window, glass);
            }
        }
    }

    refresh_tray_menu();
    refresh_window_titles();

    upsert_settings_sync(&settings, false).await?;

    init_settings_window();

    Ok(settings)
}

pub async fn update_settings_synchronize_db(sync: bool) -> Result<settings::Model, DbErr> {
    let db = db();

    let mut settings = get_global_settings();

    settings.sync = sync;

    let active_model: settings::ActiveModel = settings.into();

    let settings = settings::Entity::update(active_model.reset_all())
        .exec(db)
        .await?;

    set_global_settings(settings.clone());

    init_settings_window();

    Ok(settings)
}

pub fn setup_settings() {
    get_app().manage(Mutex::new(settings::Model::default()));

    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let is_first_run = get_last_clipboard_db().await.is_err();

            let mut settings = get_settings_db().await.expect("Failed to get settings");

            if is_first_run {
                settings.display_scale = get_monitor_scale_factor();
                settings.language = get_system_language().to_string();

                // Local only: an empty history is not proof of a new install, and
                // uploading here would overwrite the synced settings with defaults.
                let active_model: settings::ActiveModel = settings.into();
                let settings = settings::Entity::update(active_model.reset_all())
                    .exec(db())
                    .await
                    .expect("Failed to update settings");
                set_global_settings(settings);

                // Show window on first launch so users know the app is running
                crate::window::service::toggle_main_window();
            }
        })
    });
}

pub async fn update_settings_text_matchers(
    text_matchers: Vec<TextMatcher>,
) -> Result<Vec<TextMatcher>, AppError> {
    let mut settings = get_global_settings();

    settings.text_matchers = json!(text_matchers);

    let active_model: settings::ActiveModel = settings.into();

    let settings = settings::Entity::update(active_model.reset_all())
        .exec(db())
        .await?;

    set_global_settings(settings.clone());

    init_settings_window();

    upsert_settings_sync(&settings, false).await?;

    Ok(text_matchers)
}

pub async fn update_settings_commands(
    commands: Vec<CustomCommand>,
) -> Result<Vec<CustomCommand>, AppError> {
    let mut settings = get_global_settings();

    settings.commands = json!(commands);

    let active_model: settings::ActiveModel = settings.into();

    let settings = settings::Entity::update(active_model.reset_all())
        .exec(db())
        .await?;

    set_global_settings(settings.clone());

    init_settings_window();

    upsert_settings_sync(&settings, false).await?;

    Ok(commands)
}

pub async fn update_settings_from_sync(
    remote_settings: HashMap<String, serde_json::Value>,
) -> Result<(), common::types::sync::SyncError> {
    // Return early if no settings to process
    if remote_settings.is_empty() {
        return Ok(());
    }

    let db = db();
    let current_settings = get_global_settings();

    // Handle encryption state changes
    let remote_encryption = remote_settings
        .get("encryption")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let mut remote_settings = remote_settings;

    // Skip encryption as it is handled separately
    remote_settings.remove("encryption");
    // Skip display_scale as it is calculated on first time setup
    remote_settings.remove("display_scale");
    // Skip startup as it users choice
    remote_settings.remove("startup");

    let local_encryption = current_settings.encryption;

    match (local_encryption, remote_encryption, is_encryption_key_set()) {
        // Local unencrypted -> Remote encrypted
        (false, true, false) => {
            printlog!("Local unencrypted -> Remote encrypted");
            remote_settings.insert("encryption".to_string(), serde_json::Value::Bool(true));
            init_password_lock_event(PasswordAction::Encrypt);
        }
        // Local encrypted -> Remote unencrypted, no key
        (true, false, false) => {
            printlog!("Local encrypted -> Remote unencrypted, no key");
            init_password_lock_event(PasswordAction::SyncDecrypt);
        }
        // Local encrypted -> Remote unencrypted, has key
        (true, false, true) => {
            printlog!("Local encrypted -> Remote unencrypted, has key");

            remote_settings.insert("encryption".to_string(), serde_json::Value::Bool(false));

            decrypt_all_clipboards()
                .await
                .expect("Failed to decrypt clipboards");
            clear_encryption_key();
        }
        _ => {}
    }

    // Convert current settings to Value to get the schema structure
    let current_value = serde_json::to_value(&current_settings)?;

    // Merge the remote settings with current settings
    // This preserves the structure and types of the current settings
    // while only updating fields that exist in both
    let merged_value = match current_value {
        serde_json::Value::Object(mut map) => {
            for (key, value) in remote_settings {
                if map.contains_key(&key) {
                    // Only update if types match or can be converted
                    if let Ok(converted) =
                        serde_json::from_value::<serde_json::Value>(value.clone())
                    {
                        map.insert(key, converted);
                    }
                }
            }
            serde_json::Value::Object(map)
        }
        _ => return Ok(()),
    };

    // Deserialize back into settings model, ignoring errors for individual fields
    if let Ok(new_settings) = serde_json::from_value::<settings::Model>(merged_value) {
        let active_model: settings::ActiveModel = new_settings.into();

        let settings = settings::Entity::update(active_model.reset_all())
            .exec(db)
            .await?;

        let commands_changed = settings.commands != current_settings.commands;

        // Update global settings
        set_global_settings(settings);

        if commands_changed {
            reload_global_hotkeys().await;
        }

        // Notify UI of settings change
        init_settings_window();

        printlog!("(remote) applied settings");
    }

    Ok(())
}

pub fn init_settings_window() {
    get_app()
        .emit_to(
            EventTarget::any(),
            ListenEvent::InitSettings.to_string().as_str(),
            (),
        )
        .expect("Failed to emit download progress event");
}

pub fn get_global_settings() -> settings::Model {
    let state = get_app().state::<Mutex<settings::Model>>();
    let locked_settings = state.lock().expect("Failed to lock settings");
    locked_settings.clone()
}

pub fn set_global_settings(settings: settings::Model) {
    let state = get_app().state::<Mutex<settings::Model>>();
    let mut locked_settings = state.lock().expect("Failed to lock settings");
    *locked_settings = settings;
}
