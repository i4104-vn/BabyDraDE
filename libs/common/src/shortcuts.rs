
use serde::{Deserialize, Serialize};

use crate::KeyboardAction;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShortcutTarget {
    Command(String),
    Action(KeyboardAction),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutBinding {
    pub id: String,
    pub combo: String,
    pub target: ShortcutTarget,
    #[serde(default = "crate::default_true")]
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutManifest {
    pub owner: String,
    pub revision: u64,
    pub bindings: Vec<ShortcutBinding>,
}
