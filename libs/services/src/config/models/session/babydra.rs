use crate::models::{
    AutostartConfig, LockscreenConfig, NotificationConfig, PowerConfig, WallpaperConfig,
};
use serde::{Deserialize, Serialize};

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
    pub lockscreen: LockscreenConfig,
    #[serde(default)]
    pub notification: NotificationConfig,
}
