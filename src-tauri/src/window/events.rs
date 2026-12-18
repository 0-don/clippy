use crate::app::global::get_main_window;
use crate::hotkeys::manager::unregister_hotkeys;
use crate::hotkeys::state::{get_hotkey_running, get_window_stop_tx};
use crate::prelude::*;
use common::types::enums::ListenEvent;
use tauri::{Emitter, WindowEvent};
use tokio::sync::oneshot;

/// Whether losing focus should hide the window.
///
/// Debug builds keep it open so the devtools can be used, which also means the
/// release behaviour goes untested. `CLIPPY_HIDE_ON_BLUR=1` opts a debug build
/// back in.
fn hide_on_blur() -> bool {
    !cfg!(debug_assertions) || std::env::var_os("CLIPPY_HIDE_ON_BLUR").is_some()
}

pub fn setup_window_event_listener() {
    get_main_window().on_window_event(|event| {
        if !get_main_window().is_visible().unwrap_or(false) {
            return;
        }

        match event {
            WindowEvent::Focused(true) => {
                let (tx, rx) = oneshot::channel();
                *get_window_stop_tx() = Some(tx);

                tauri::async_runtime::spawn(async move {
                    if tokio::time::timeout(std::time::Duration::from_secs(5), rx)
                        .await
                        .is_err()
                    {
                        unregister_hotkeys(false);
                        if let Err(e) = get_main_window().emit(
                            ListenEvent::EnableGlobalHotkeyEvent.to_string().as_str(),
                            false,
                        ) {
                            printlog!("window: failed to emit hotkey state: {e}");
                        }
                        *get_hotkey_running() = false;
                    }
                });
            }
            WindowEvent::Focused(false) => {
                tauri::async_runtime::spawn(async {
                    if cfg!(target_os = "linux") {
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    }

                    // Showing the window can blur and refocus it within a few ms.
                    if get_main_window().is_focused().unwrap_or(false) {
                        return;
                    }

                    if *get_hotkey_running() {
                        return *get_hotkey_running() = false;
                    }

                    if let Some(tx) = get_window_stop_tx().take() {
                        tx.send(()).unwrap_or(());
                    }

                    if hide_on_blur() {
                        if let Err(e) = get_main_window().hide() {
                            printlog!("window: failed to hide: {e}");
                        }
                    }

                    unregister_hotkeys(false);
                });
            }
            _ => {}
        }
    });
}
