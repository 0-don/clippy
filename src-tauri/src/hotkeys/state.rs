use crate::app::global::get_app;
use common::types::types::Key;
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
};
use tauri::Manager;
use tokio::sync::oneshot;

#[derive(Default)]
pub struct HotkeyState {
    running: Mutex<bool>,
    global: Mutex<HashMap<u32, Key>>,
    window: Mutex<HashMap<u32, Key>>,
    hotkey_stop: Mutex<Option<oneshot::Sender<()>>>,
    window_stop: Mutex<Option<oneshot::Sender<()>>>,
}

fn state() -> &'static HotkeyState {
    get_app().state::<HotkeyState>().inner()
}

// A panic while a guard is held must not take the hotkeys down with it.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn get_hotkey_running() -> MutexGuard<'static, bool> {
    lock(&state().running)
}

pub fn get_global_hotkey_store() -> MutexGuard<'static, HashMap<u32, Key>> {
    lock(&state().global)
}

pub fn get_window_hotkey_store() -> MutexGuard<'static, HashMap<u32, Key>> {
    lock(&state().window)
}

pub fn get_hotkey_stop_tx() -> MutexGuard<'static, Option<oneshot::Sender<()>>> {
    lock(&state().hotkey_stop)
}

pub fn get_window_stop_tx() -> MutexGuard<'static, Option<oneshot::Sender<()>>> {
    lock(&state().window_stop)
}
