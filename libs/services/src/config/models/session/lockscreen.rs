use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LockscreenConfig {
    #[serde(default)]
    pub background: String,
    #[serde(default)]
    pub avatar: String,
    #[serde(default = "common::default_true")]
    pub cava_enabled: bool,
}

impl Default for LockscreenConfig {
    fn default() -> Self {
        Self {
            background: String::new(),
            avatar: String::new(),
            cava_enabled: common::default_true(),
        }
    }
}
