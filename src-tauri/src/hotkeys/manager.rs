use crate::app::global::get_app;
use crate::hotkeys::service::get_all_hotkeys_db;
use crate::hotkeys::state::{get_global_hotkey_store, get_window_hotkey_store};
use crate::prelude::*;
use crate::settings::service::get_global_settings;
use common::{
    constants::GLOBAL_EVENTS,
    types::types::{CustomCommand, Key},
};
use global_hotkey::{hotkey::HotKey, GlobalHotKeyManager};
use std::cell::RefCell;

// global-hotkey binds a manager to the thread that created it (a message window on
// Windows, the main run loop on macOS), so the managers never leave the main thread.
thread_local! {
    static GLOBAL_MANAGER: RefCell<Option<GlobalHotKeyManager>> = const { RefCell::new(None) };
    static WINDOW_MANAGER: RefCell<Option<GlobalHotKeyManager>> = const { RefCell::new(None) };
}

fn on_main_thread(task: impl FnOnce() + Send + 'static) {
    if let Err(e) = get_app().run_on_main_thread(task) {
        printlog!("hotkeys: main thread unavailable: {:?}", e);
    }
}

fn new_manager() -> Option<GlobalHotKeyManager> {
    GlobalHotKeyManager::new()
        .inspect_err(|e| printlog!("hotkeys: failed to create manager: {:?}", e))
        .ok()
}

pub fn register_hotkeys(global_only: bool) {
    on_main_thread(move || register_hotkeys_inner(global_only));
}

pub fn unregister_hotkeys(global_only: bool) {
    on_main_thread(move || unregister_hotkeys_inner(global_only));
}

fn register_hotkeys_inner(global_only: bool) {
    // Always register global hotkeys
    {
        let mut global_hotkeys_to_register = Vec::new();
        for hotkey in get_global_hotkey_store().values_mut() {
            if !hotkey.state {
                global_hotkeys_to_register.push(hotkey.hotkey);
                hotkey.state = true;
            }
        }

        if !global_hotkeys_to_register.is_empty() {
            GLOBAL_MANAGER.with_borrow_mut(|manager| {
                if manager.is_none() {
                    *manager = new_manager();
                }
                if let Some(manager) = manager {
                    if let Err(e) = manager.register_all(&global_hotkeys_to_register) {
                        printlog!("register_global_hotkeys error: {:?}", e);
                    }
                }
            });
        }
    }

    // Register window hotkeys only if not global_only
    if !global_only {
        let window_hotkeys_to_register: Vec<HotKey> = get_window_hotkey_store()
            .values()
            .map(|k| k.hotkey)
            .collect();

        if !window_hotkeys_to_register.is_empty() {
            WINDOW_MANAGER.with_borrow_mut(|manager| {
                *manager = new_manager();
                if let Some(manager) = manager {
                    if let Err(e) = manager.register_all(&window_hotkeys_to_register) {
                        printlog!("register_window_hotkeys error: {:?}", e);
                    }
                }
            });
        }
    }
}

fn unregister_hotkeys_inner(global_only: bool) {
    // Unregister global hotkeys only if explicitly requested (app shutdown)
    if global_only {
        let mut global_hotkeys_to_unregister = Vec::new();
        for hotkey in get_global_hotkey_store().values_mut() {
            if hotkey.state {
                global_hotkeys_to_unregister.push(hotkey.hotkey);
                hotkey.state = false;
            }
        }

        if !global_hotkeys_to_unregister.is_empty() {
            GLOBAL_MANAGER.with_borrow(|manager| {
                if let Some(Err(e)) = manager
                    .as_ref()
                    .map(|manager| manager.unregister_all(&global_hotkeys_to_unregister))
                {
                    printlog!("unregister_global_hotkeys error: {:?}", e);
                }
            });
        }
    } else {
        // Dropping the manager unregisters all of its hotkeys.
        WINDOW_MANAGER.set(None);
    }
}

fn insert_global_hotkey_into_store(key: Key) {
    let mut hotkeys_lock = get_global_hotkey_store();

    if hotkeys_lock.get(&key.id).is_some() {
        hotkeys_lock
            .remove(&key.id)
            .expect("Failed to remove hotkey");
    }
    hotkeys_lock.insert(key.id, key);
}

fn insert_window_hotkey_into_store(key: Key) {
    let mut hotkeys_lock = get_window_hotkey_store();

    if hotkeys_lock.get(&key.id).is_some() {
        hotkeys_lock
            .remove(&key.id)
            .expect("Failed to remove hotkey");
    }
    hotkeys_lock.insert(key.id, key);
}

pub async fn upsert_hotkeys_in_store() -> Result<(), common::types::sync::SyncError> {
    // Clear both stores
    get_global_hotkey_store().clear();
    get_window_hotkey_store().clear();

    let hotkeys = get_all_hotkeys_db().await?;

    // Process database hotkeys
    for hotkey in hotkeys {
        if !hotkey.status || hotkey.key.eq_ignore_ascii_case("none") {
            continue;
        }
        let hotkey_str = parse_shortcut(
            hotkey.ctrl,
            hotkey.alt,
            hotkey.shift,
            hotkey.super_key,
            &format_key_for_parsing(&hotkey.key.to_uppercase()),
        );

        let key: HotKey = hotkey_str.parse()?;

        let key_struct = Key {
            id: key.id(),
            state: false,
            is_global: GLOBAL_EVENTS.contains(&hotkey.event),
            event: hotkey.event.clone(),
            key_str: hotkey_str,
            ctrl: hotkey.ctrl,
            alt: hotkey.alt,
            shift: hotkey.shift,
            super_key: hotkey.super_key,
            key: hotkey.key,
            hotkey: key,
        };

        // Insert into appropriate store based on whether it's a global event
        if GLOBAL_EVENTS.contains(&hotkey.event) {
            insert_global_hotkey_into_store(key_struct);
        } else {
            insert_window_hotkey_into_store(key_struct);
        }
    }

    // Add digit and numpad hotkeys (these are window-specific)
    for i in 1..=9 {
        let hotkey_digit = parse_shortcut(false, false, false, false, &format!("Digit{}", i));
        let key_digit: HotKey = hotkey_digit.parse()?;
        let hotkey_num = parse_shortcut(false, false, false, false, &format!("Numpad{}", i));
        let key_num: HotKey = hotkey_num.parse()?;

        let key_structs = vec![
            Key {
                id: key_digit.id(),
                state: false,
                is_global: false,
                event: format!("digit_{}", i),
                key_str: hotkey_digit,
                ctrl: false,
                alt: false,
                shift: false,
                super_key: false,
                key: i.to_string(),
                hotkey: key_digit,
            },
            Key {
                id: key_num.id(),
                state: false,
                is_global: false,
                event: format!("num_{}", i),
                key_str: hotkey_num,
                ctrl: false,
                alt: false,
                shift: false,
                super_key: false,
                key: i.to_string(),
                hotkey: key_num,
            },
        ];

        for key_struct in key_structs {
            insert_window_hotkey_into_store(key_struct);
        }
    }

    // Commands are global so they work while Clippy is hidden; a clashing combo keeps the built-in one.
    for command in CustomCommand::from_json_value(&get_global_settings().commands) {
        if !command.has_hotkey() {
            continue;
        }

        let hotkey_str = parse_shortcut(
            command.ctrl,
            command.alt,
            command.shift,
            command.super_key,
            &format_key_for_parsing(&command.key.to_uppercase()),
        );
        let Ok(key) = hotkey_str.parse::<HotKey>() else {
            printlog!(
                "command {:?} has an invalid hotkey: {hotkey_str}",
                command.name
            );
            continue;
        };

        let taken = get_global_hotkey_store().contains_key(&key.id())
            || get_window_hotkey_store().contains_key(&key.id());
        if taken {
            printlog!(
                "command {:?} hotkey {hotkey_str} is already in use",
                command.name
            );
            continue;
        }

        insert_global_hotkey_into_store(Key {
            id: key.id(),
            state: false,
            is_global: true,
            event: command.hotkey_event(),
            key_str: hotkey_str,
            ctrl: command.ctrl,
            alt: command.alt,
            shift: command.shift,
            super_key: command.super_key,
            key: command.key,
            hotkey: key,
        });
    }

    Ok(())
}

pub async fn reload_global_hotkeys() {
    unregister_hotkeys(true);

    if let Err(e) = upsert_hotkeys_in_store().await {
        printlog!("Failed to upsert hotkeys in store: {:?}", e);
    }

    register_hotkeys(true);
}

pub fn parse_shortcut(ctrl: bool, alt: bool, shift: bool, super_key: bool, key: &str) -> String {
    let mut modifiers = String::new();
    if ctrl {
        modifiers += "CmdOrCtrl+";
    }
    if super_key {
        modifiers += "Super+";
    }
    if alt {
        modifiers += "Alt+";
    }
    if shift {
        modifiers += "Shift+";
    }
    let result = format!("{}{}", modifiers, key.to_uppercase());
    result
}

fn format_key_for_parsing(key: &str) -> String {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c @ '0'..='9'), None) => format!("Digit{c}"),
        (Some(c), None) if c.is_ascii_alphabetic() => format!("Key{}", c.to_ascii_uppercase()),
        // Named keys (F13, ArrowUp, NumpadAdd, MediaPlayPause) are parsed by name.
        _ => key.to_uppercase(),
    }
}
