
use serde::{Deserialize, Serialize};

fn default_swipe_threshold() -> f64 {
    100.0
}

fn default_four_finger_swipe_threshold() -> f64 {
    120.0
}

fn default_touch_swipe_threshold() -> f64 {
    80.0
}

fn default_touch_tap_timeout_ms() -> u64 {
    200
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct GestureConfig {
    #[serde(default = "common::default_true")]
    pub three_finger_swipe_window: bool,
    #[serde(default = "common::default_true")]
    pub three_finger_swipe_up_maximize: bool,
    #[serde(default = "common::default_true")]
    pub three_finger_swipe_down_minimize: bool,
    #[serde(default = "common::default_true")]
    pub four_finger_swipe_window: bool,
    #[serde(default = "common::default_true")]
    pub four_finger_swipe_down_close: bool,
    #[serde(default = "common::default_true")]
    pub four_finger_swipe_up_fullscreen: bool,
    #[serde(default = "default_swipe_threshold")]
    pub swipe_threshold: f64,
    #[serde(default = "default_four_finger_swipe_threshold")]
    pub four_finger_swipe_threshold: f64,
    #[serde(default = "common::default_true")]
    pub touch_two_finger_swipe_window: bool,
    #[serde(default = "common::default_true")]
    pub touch_two_finger_swipe_down_minimize: bool,
    #[serde(default = "common::default_true")]
    pub touch_three_finger_tap: bool,
    #[serde(default = "default_touch_swipe_threshold")]
    pub touch_swipe_threshold: f64,
    #[serde(default = "default_touch_tap_timeout_ms")]
    pub touch_tap_timeout_ms: u64,
}

impl Default for GestureConfig {
    fn default() -> Self {
        Self {
            three_finger_swipe_window: true,
            three_finger_swipe_up_maximize: true,
            three_finger_swipe_down_minimize: true,
            four_finger_swipe_window: true,
            four_finger_swipe_down_close: true,
            four_finger_swipe_up_fullscreen: true,
            swipe_threshold: default_swipe_threshold(),
            four_finger_swipe_threshold: default_four_finger_swipe_threshold(),
            touch_two_finger_swipe_window: true,
            touch_two_finger_swipe_down_minimize: true,
            touch_three_finger_tap: true,
            touch_swipe_threshold: default_touch_swipe_threshold(),
            touch_tap_timeout_ms: default_touch_tap_timeout_ms(),
        }
    }
}
