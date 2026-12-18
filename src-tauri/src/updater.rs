use crate::app::global::get_app;
use crate::prelude::*;
use crate::settings::service::get_global_settings;
use common::types::enums::Language;
use std::time::Duration;
use tauri::utils::{config::BundleType, platform::bundle_type};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;

const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

/// Only GitHub release installs update themselves. Package manager installs
/// (AUR, COPR, deb, rpm) and the portable exe carry no or another bundle type.
fn from_github_release() -> bool {
    matches!(
        bundle_type(),
        Some(BundleType::Nsis | BundleType::Msi | BundleType::App | BundleType::AppImage)
    )
}

pub fn setup_updater() {
    if !from_github_release() {
        return;
    }
    tauri::async_runtime::spawn(async {
        let mut declined = None;
        loop {
            if let Err(e) = check(&mut declined).await {
                printlog!("updater: {e}");
            }
            tokio::time::sleep(CHECK_INTERVAL).await;
        }
    });
}

async fn check(declined: &mut Option<String>) -> tauri_plugin_updater::Result<()> {
    let Some(update) = get_app().updater()?.check().await? else {
        return Ok(());
    };
    if declined.as_deref() == Some(update.version.as_str()) {
        return Ok(());
    }

    let labels = Language::from_iso_code(&get_global_settings().language).update_labels();
    let (tx, rx) = tokio::sync::oneshot::channel();
    get_app()
        .dialog()
        .message(labels.message.replace("{version}", &update.version))
        .title("Clippy")
        .kind(MessageDialogKind::Info)
        .buttons(MessageDialogButtons::OkCancelCustom(
            labels.install.to_string(),
            labels.later.to_string(),
        ))
        .show(move |install| {
            let _ = tx.send(install);
        });

    if !rx.await.unwrap_or(false) {
        *declined = Some(update.version);
        return Ok(());
    }

    update.download_and_install(|_, _| {}, || {}).await?;
    get_app().restart()
}
