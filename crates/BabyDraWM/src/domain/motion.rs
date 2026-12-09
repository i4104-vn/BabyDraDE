use animation::{slide_in, slide_out, AnimationSpec, PanelMotion};
use common::SlideDirection;
use std::time::{Duration, Instant};

const TOOLBAR_SLIDE_DISTANCE: i32 = 35;
const TOOLBAR_ENTER_DURATION_MS: u64 = 180;
const TOOLBAR_EXIT_DURATION_MS: u64 = 160;

pub fn settings_panel(now: Instant, offset_x: f64) -> PanelMotion {
    PanelMotion::opening_from_at(offset_x, now)
}

pub fn screenshot_toolbar_enter() -> AnimationSpec {
    slide_in(
        SlideDirection::Up,
        TOOLBAR_SLIDE_DISTANCE,
        Duration::from_millis(TOOLBAR_ENTER_DURATION_MS),
    )
}

pub fn screenshot_toolbar_exit(opacity: f64) -> AnimationSpec {
    slide_out(
        SlideDirection::Up,
        TOOLBAR_SLIDE_DISTANCE,
        opacity,
        Duration::from_millis(TOOLBAR_EXIT_DURATION_MS),
    )
}
