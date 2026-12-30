#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent user gesture toggles loaded from settings config"
)]
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GesturePolicy {
    pub(crate) swipe_threshold: f64,
    pub(crate) four_finger_swipe_threshold: f64,
    pub(crate) touch_swipe_threshold: f64,
    pub(crate) touch_tap_timeout_ms: u64,
    pub(crate) three_finger_swipe_window: bool,
    pub(crate) three_finger_swipe_up_maximize: bool,
    pub(crate) three_finger_swipe_down_minimize: bool,
    pub(crate) four_finger_swipe_window: bool,
    pub(crate) four_finger_swipe_up_fullscreen: bool,
    pub(crate) four_finger_swipe_down_close: bool,
    pub(crate) touch_two_finger_swipe_window: bool,
    pub(crate) touch_two_finger_swipe_down_minimize: bool,
    pub(crate) touch_three_finger_tap: bool,
}
