
use serde::{Deserialize, Serialize};

fn default_wallpaper_mode() -> String {
    "static".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct WallpaperConfig {
    #[serde(default)]
    pub current: String,
    #[serde(default = "default_wallpaper_mode")]
    pub mode: String,
}
