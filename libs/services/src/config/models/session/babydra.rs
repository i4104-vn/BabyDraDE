
use serde::{Deserialize, Serialize};

use crate::models::{AutostartConfig, NotificationConfig, PowerConfig, WallpaperConfig};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct BabyDraConfig {
    #[serde(rename = "1st", default)]
    pub first_login: bool,
    #[serde(default)]
    pub autostart: AutostartConfig,
    #[serde(default)]
    pub power: PowerConfig,
    #[serde(default)]
    pub wallpaper: WallpaperConfig,
    #[serde(default)]
    pub notification: NotificationConfig,
}
