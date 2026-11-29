
use serde::{Deserialize, Serialize};

fn default_theme() -> String {
    "Adwaita".to_string()
}

fn default_size() -> u32 {
    24
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CursorConfig {
    #[serde(default = "default_theme")]
    pub theme: String,

    #[serde(default = "default_size")]
    pub size: u32,

    #[serde(default)]
    pub hotspot_x: u32,

    #[serde(default)]
    pub hotspot_y: u32,
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            size: default_size(),
            hotspot_x: 0,
            hotspot_y: 0,
        }
    }
}
