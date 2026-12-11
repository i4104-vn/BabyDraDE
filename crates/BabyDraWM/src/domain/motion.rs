use animation::{slide_in, slide_out, AnimationSpec};
use common::constants::screenshot::{
    TOOLBAR_ENTER_DURATION, TOOLBAR_EXIT_DURATION, TOOLBAR_SLIDE_DISTANCE,
};
use common::SlideDirection;

pub fn screenshot_toolbar_enter() -> AnimationSpec {
    slide_in(
        SlideDirection::Up,
        TOOLBAR_SLIDE_DISTANCE,
        TOOLBAR_ENTER_DURATION,
    )
}

pub fn screenshot_toolbar_exit(opacity: f64) -> AnimationSpec {
    slide_out(
        SlideDirection::Up,
        TOOLBAR_SLIDE_DISTANCE,
        opacity,
        TOOLBAR_EXIT_DURATION,
    )
}
