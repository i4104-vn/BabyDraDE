
use serde::{Deserialize, Serialize};

fn default_clipboard_max_items() -> usize {
    20
}

fn default_clipboard_modifiers() -> String {
    "W".to_string()
}

fn default_clipboard_key() -> String {
    "v".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ClipboardConfig {
    #[serde(default = "common::default_true")]
    pub enabled: bool,
    #[serde(default = "default_clipboard_max_items")]
    pub max_items: usize,
    #[serde(default = "default_clipboard_modifiers")]
    pub shortcut_modifiers: String,
    #[serde(default = "default_clipboard_key")]
    pub shortcut_key: String,
}

impl Default for ClipboardConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_items: default_clipboard_max_items(),
            shortcut_modifiers: default_clipboard_modifiers(),
            shortcut_key: default_clipboard_key(),
        }
    }
}
