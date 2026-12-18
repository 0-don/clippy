use crate::app::global::get_app;
use common::types::orm_query::FullClipboardDto;
use moka::sync::Cache;
use std::time::Duration;
use tauri::Manager;

/// Decrypted search results, so encrypted search does not decrypt every row per keystroke.
pub struct ClipboardCache(Cache<String, Vec<FullClipboardDto>>);

impl Default for ClipboardCache {
    fn default() -> Self {
        Self(
            Cache::builder()
                .time_to_live(Duration::from_secs(300))
                .build(),
        )
    }
}

pub fn get_cache() -> &'static Cache<String, Vec<FullClipboardDto>> {
    &get_app().state::<ClipboardCache>().inner().0
}
