use crate::{
    prelude::*,
    service::{
        p2p,
        settings::{get_global_settings, init_settings_window, set_global_settings},
        sync::{
            get_sync_provider, get_sync_status, sync_disconnect as disconnect,
            sync_reconnect as reconnect, sync_toggle, upsert_settings_sync,
        },
    },
    tao::connection::db,
};
use common::types::{
    sync::{DeviceInfo, SyncStatus},
    types::CommandError,
};
use entity::settings::{self, ActiveModel};
use sea_orm::{ActiveModelTrait, EntityTrait};
use std::collections::HashMap;

#[tauri::command]
pub async fn sync_authenticate_toggle() -> Result<bool, CommandError> {
    sync_toggle().await
}

#[derive(serde::Serialize)]
pub struct Devices {
    this_device: String,
    online: bool,
    devices: Vec<DeviceInfo>,
    statuses: HashMap<String, p2p::PeerStatus>,
}

#[tauri::command]
pub fn get_devices() -> Devices {
    Devices {
        this_device: p2p::device_id(),
        online: p2p::is_online(),
        devices: p2p::devices(),
        statuses: p2p::peer_statuses(),
    }
}

#[tauri::command]
pub fn sync_status() -> SyncStatus {
    get_sync_status()
}

#[tauri::command]
pub async fn sync_disconnect() -> Result<(), CommandError> {
    disconnect().await
}

#[tauri::command]
pub async fn sync_reconnect() -> Result<bool, CommandError> {
    reconnect().await
}

#[tauri::command]
pub async fn sync_limit_change(sync_limit: i32) -> Result<settings::Model, CommandError> {
    let db = db();
    let mut settings = get_global_settings();

    settings.sync_limit = sync_limit;

    let active_model: ActiveModel = settings.into();

    let settings = settings::Entity::update(active_model.reset_all())
        .exec(db)
        .await?;

    if settings.sync {
        let remote_settings = settings.clone();
        tauri::async_runtime::spawn(async move {
            let Ok(provider) = get_sync_provider().await else {
                return;
            };
            let cleaned = match provider.fetch_all_clipboards().await {
                Ok(remote) => provider
                    .cleanup_old_clipboards(&remote)
                    .await
                    .map_err(|e| e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            if let Err(e) = cleaned {
                printlog!("(remote) failed to apply the new sync limit: {}", e);
            }
            if let Err(e) = upsert_settings_sync(&remote_settings, false).await {
                printlog!("(remote) failed to upload settings: {:?}", e);
            }
        });
    }

    set_global_settings(settings.clone());
    init_settings_window();

    Ok(settings)
}
