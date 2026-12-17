use global_hotkey::hotkey::HotKey;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    pub db: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Progress {
    pub label: String,
    pub total: usize,
    pub current: usize,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DataPath {
    pub config_path: String,
    pub db_file_path: String,
    pub config_file_path: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DatabaseInfo {
    pub records: u64,
    pub size: u64,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Key {
    pub id: u32,
    pub state: bool,
    pub is_global: bool,
    pub key_str: String,
    pub event: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_key: bool,
    pub key: String,
    pub hotkey: HotKey,
}

#[derive(Debug)]
pub enum KeyboardLayout {
    Qwerty,
    Qwertz,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum CommandError {
    Error(String),
}

impl CommandError {
    pub fn new(msg: &str) -> Self {
        CommandError::Error(msg.to_string())
    }
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let CommandError::Error(msg) = self;
        f.write_str(msg)
    }
}

impl std::error::Error for CommandError {}

impl From<sea_orm::DbErr> for CommandError {
    fn from(err: sea_orm::DbErr) -> Self {
        CommandError::Error(err.to_string())
    }
}

impl From<serde_json::Error> for CommandError {
    fn from(err: serde_json::Error) -> Self {
        CommandError::Error(err.to_string())
    }
}

impl From<std::io::Error> for CommandError {
    fn from(err: std::io::Error) -> Self {
        CommandError::Error(err.to_string())
    }
}

impl From<Box<dyn std::error::Error + Send + Sync>> for CommandError {
    fn from(err: Box<dyn std::error::Error + Send + Sync>) -> Self {
        CommandError::Error(err.to_string())
    }
}

#[derive(PartialEq, Eq, Hash, Serialize, Deserialize, Debug, Clone)]
pub struct TextMatcher {
    match_expression: String, // or search_expression
    substitution: String,     // or replacement_text
    enabled: bool,
}

impl TextMatcher {
    pub fn replace_matches(&self, text: &str) -> Option<String> {
        if !self.enabled || self.match_expression.is_empty() {
            return None;
        }

        match regex::RegexBuilder::new(&self.match_expression)
            .case_insensitive(true)
            .build()
        {
            Ok(regex) => {
                let replaced = regex.replace_all(text, &self.substitution);
                if replaced != text {
                    Some(replaced.into_owned())
                } else {
                    None
                }
            }
            Err(_) => None,
        }
    }

    pub fn from_json_value(value: &JsonValue) -> Vec<Self> {
        match value {
            JsonValue::Array(arr) => serde_json::from_value(json!(arr)).unwrap_or_else(|_| vec![]),
            _ => vec![],
        }
    }
}

pub const COMMAND_EVENT_PREFIX: &str = "command:";

#[derive(PartialEq, Eq, Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct CommandScript {
    pub interpreter: String,
    pub script: String,
}

/// One script per OS, because commands sync between machines running different systems.
#[derive(PartialEq, Eq, Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct CommandScripts {
    pub linux: CommandScript,
    pub windows: CommandScript,
    pub macos: CommandScript,
}

impl CommandScripts {
    pub fn current(&self) -> &CommandScript {
        if cfg!(target_os = "windows") {
            &self.windows
        } else if cfg!(target_os = "macos") {
            &self.macos
        } else {
            &self.linux
        }
    }
}

#[derive(PartialEq, Eq, Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct CustomCommand {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_key: bool,
    pub key: String,
    pub output: String,
    pub target: String,
    pub scripts: CommandScripts,
}

impl CustomCommand {
    pub fn from_json_value(value: &JsonValue) -> Vec<Self> {
        match value {
            JsonValue::Array(arr) => serde_json::from_value(json!(arr)).unwrap_or_else(|_| vec![]),
            _ => vec![],
        }
    }

    pub fn hotkey_event(&self) -> String {
        format!("{COMMAND_EVENT_PREFIX}{}", self.id)
    }

    pub fn has_hotkey(&self) -> bool {
        self.enabled
            && !self.key.is_empty()
            && !self.key.eq_ignore_ascii_case("none")
            && !self.scripts.current().script.trim().is_empty()
    }
}
