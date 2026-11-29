
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MouseConfig {
    pub(crate) natural_scroll: bool,
    pub(crate) speed: Option<f64>,
    pub(crate) middle_emulation: bool,
}

impl Default for MouseConfig {
    fn default() -> Self {
        Self {
            natural_scroll: false,
            speed: None,
            middle_emulation: false,
        }
    }
}

impl From<services::models::MouseConfig> for MouseConfig {
    fn from(cfg: services::models::MouseConfig) -> Self {
        Self {
            natural_scroll: cfg.natural_scroll,
            speed: cfg.speed.map(|s| s.clamp(-1.0, 1.0)),
            middle_emulation: cfg.middle_emulation,
        }
    }
}

impl MouseConfig {
    pub(crate) fn load() -> Self {
        let shared_cfg = services::config::load_mouse_config();
        Self::from(shared_cfg)
    }
}


pub(crate) struct TouchpadConfig {
    pub(crate) tap_to_click: bool,
    pub(crate) tap_drag: bool,
    pub(crate) tap_drag_lock: bool,
    pub(crate) button_map: smithay::reexports::input::TapButtonMap,
    pub(crate) dwt: bool,
    pub(crate) natural_scroll: bool,
    pub(crate) speed: Option<f64>,
}

impl Default for TouchpadConfig {
    fn default() -> Self {
        Self {
            tap_to_click: true,
            tap_drag: true,
            tap_drag_lock: false,
            button_map: smithay::reexports::input::TapButtonMap::LeftRightMiddle,
            dwt: true,
            natural_scroll: false,
            speed: None,
        }
    }
}

impl From<services::models::TouchpadConfig> for TouchpadConfig {
    fn from(cfg: services::models::TouchpadConfig) -> Self {
        let button_map = match cfg.button_map.as_str() {
            "lmr" => smithay::reexports::input::TapButtonMap::LeftMiddleRight,
            _ => smithay::reexports::input::TapButtonMap::LeftRightMiddle,
        };

        Self {
            tap_to_click: cfg.tap_to_click,
            tap_drag: cfg.tap_drag,
            tap_drag_lock: cfg.tap_drag_lock,
            button_map,
            dwt: cfg.dwt,
            natural_scroll: cfg.natural_scroll,
            speed: cfg.speed.map(|s| s.clamp(-1.0, 1.0)),
        }
    }
}

impl TouchpadConfig {
    pub(crate) fn load() -> Self {
        let shared_cfg = services::config::load_touchpad_config();
        Self::from(shared_cfg)
    }
}
