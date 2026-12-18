use common::types::enums::WebWindow;
use sea_orm::Iden;
use std::sync::OnceLock;
use tauri::{AppHandle, Manager, WebviewWindow};

// The one process wide global: the handle every other piece of state hangs off.
static APP: OnceLock<AppHandle> = OnceLock::new();

pub fn set_app(app: AppHandle) {
    APP.set(app).ok();
}

pub fn get_app() -> &'static AppHandle {
    APP.get()
        .expect("the AppHandle is set first thing in setup")
}

pub fn get_main_window() -> WebviewWindow {
    get_app()
        .get_webview_window(WebWindow::Main.to_string().as_str())
        .expect("the main window is declared in tauri.conf.json")
}
