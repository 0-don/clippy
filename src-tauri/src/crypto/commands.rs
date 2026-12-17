use crate::crypto::cipher::{
    handle_password_unlock, handle_password_unlock_streaming, is_encryption_key_set,
    set_key_and_verify_password,
};
use crate::crypto::decrypt::{remove_encryption, remove_encryption_streaming};
use crate::crypto::encrypt::encrypt_all_clipboards;
use crate::error::AppError;
use crate::settings::service::{get_global_settings, update_settings_db};
use common::types::{enums::PasswordAction, orm_query::FullClipboardDto};
use serde::Serialize;
use tauri::ipc::Channel;

/// Streamed decryption events, mirroring SearchEvent. `current`/`total` drive progress;
/// `clipboards` are trimmed (heavy blobs stripped) for cheap IPC and live list fill.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "event", content = "data")]
pub enum DecryptEvent {
    Batch {
        clipboards: Vec<FullClipboardDto>,
        current: usize,
        total: usize,
    },
    Done {},
}

#[tauri::command]
pub async fn password_unlock(password: String, action: PasswordAction) -> Result<(), AppError> {
    handle_password_unlock(password, action).await
}

/// Streaming permanent-decrypt unlock (SyncDecrypt). Sends a Batch per decrypted page,
/// then Done. The frontend appends each batch to the live clipboard list.
#[tauri::command]
pub async fn password_unlock_stream(
    password: String,
    on_chunk: Channel<DecryptEvent>,
) -> Result<(), AppError> {
    let sink = on_chunk.clone();
    handle_password_unlock_streaming(password, move |clipboards, current, total| {
        sink.send(DecryptEvent::Batch {
            clipboards,
            current,
            total,
        })
        .ok();
    })
    .await?;

    on_chunk.send(DecryptEvent::Done {})?;
    Ok(())
}

#[tauri::command]
pub async fn enable_encryption(password: String, confirm_password: String) -> Result<(), AppError> {
    if is_encryption_key_set() {
        return Err(AppError::new("MAIN.ERROR.ENCRYPTION_KEY_ALREADY_SET"));
    }

    if password != confirm_password {
        return Err(AppError::new("MAIN.ERROR.PASSWORD_NOT_MATCH"));
    }

    // Matches the key of clipboards that are already encrypted, so a half-encrypted
    // database never ends up on two keys; a different password is rejected.
    set_key_and_verify_password(&password).await?;

    encrypt_all_clipboards(true).await?;

    let mut settings = get_global_settings();
    settings.encryption = true;
    update_settings_db(settings).await?;

    Ok(())
}

#[tauri::command]
pub async fn disable_encryption(password: String) -> Result<(), AppError> {
    remove_encryption(password).await
}

/// Streaming disable-encryption for the settings screen: live progress + list fill.
#[tauri::command]
pub async fn disable_encryption_stream(
    password: String,
    on_chunk: Channel<DecryptEvent>,
) -> Result<(), AppError> {
    let sink = on_chunk.clone();
    remove_encryption_streaming(password, move |clipboards, current, total| {
        sink.send(DecryptEvent::Batch {
            clipboards,
            current,
            total,
        })
        .ok();
    })
    .await?;

    on_chunk.send(DecryptEvent::Done {})?;
    Ok(())
}
