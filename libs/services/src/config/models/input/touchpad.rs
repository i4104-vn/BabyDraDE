
use serde::{Deserialize, Serialize};

fn default_button_map() -> String {
    "lrm".to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TouchpadConfig {
    #[serde(default = "common::default_true")]
    pub tap_to_click: bool,
    #[serde(default = "common::default_true")]
    pub tap_drag: bool,
    #[serde(default)]
    pub tap_drag_lock: bool,
    #[serde(default = "default_button_map")]
    pub button_map: String,
    #[serde(default = "common::default_true")]
    pub dwt: bool,
    #[serde(default)]
    pub natural_scroll: bool,
    #[serde(default)]
    pub speed: Option<f64>,
}

impl Default for TouchpadConfig {
    fn default() -> Self {
        Self {
            tap_to_click: true,
            tap_drag: true,
            tap_drag_lock: false,
            button_map: default_button_map(),
            dwt: true,
            natural_scroll: false,
            speed: None,
        }
    }
}
