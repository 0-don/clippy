use common::types::{cipher::EncryptionError, sync::SyncError};
use serde::Serialize;

/// Reaches the frontend as `{ kind, message }`; `message` is often an i18n key.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Db(#[from] sea_orm::DbErr),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Crypto(#[from] EncryptionError),
    #[error(transparent)]
    Sync(#[from] SyncError),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
    #[error("{0}")]
    Message(String),
}

impl AppError {
    pub fn new(msg: impl Into<String>) -> Self {
        AppError::Message(msg.into())
    }

    fn kind(&self) -> &'static str {
        match self {
            AppError::Db(_) => "db",
            AppError::Json(_) => "json",
            AppError::Io(_) => "io",
            AppError::Crypto(_) => "crypto",
            AppError::Sync(_) => "sync",
            AppError::Tauri(_) => "tauri",
            AppError::Message(_) => "message",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut error = serializer.serialize_struct("AppError", 2)?;
        error.serialize_field("kind", self.kind())?;
        error.serialize_field("message", &self.to_string())?;
        error.end()
    }
}
