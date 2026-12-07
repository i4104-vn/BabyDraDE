pub(crate) use crate::adapters::inbound::compositor::modules::input::models::WindowIntent;
use crate::domain::GesturePolicy;
use common::SwipeDirection;

const SCRUB_START_DISTANCE: f64 = 40.0;

pub(crate) fn is_compositor_swipe(fingers: u32) -> bool {
    fingers == 3 || fingers == 4
}

pub(crate) fn should_start_scrub(dx: f64, dy: f64, cfg: &GesturePolicy) -> bool {
    cfg.three_finger_swipe_window && dx.abs() >= SCRUB_START_DISTANCE && dx.abs() > dy.abs()
}

pub(crate) fn touchpad_swipe_intent(
    fingers: u32,
    delta: (f64, f64),
    cfg: &GesturePolicy,
) -> Option<WindowIntent> {
    let threshold = if fingers == 4 {
        cfg.four_finger_swipe_threshold
    } else {
        cfg.swipe_threshold
    };
    let direction = SwipeDirection::from_delta(delta.0, delta.1, threshold)?;
    match (fingers, direction) {
        (3, SwipeDirection::Left | SwipeDirection::Right) if cfg.three_finger_swipe_window => {
            Some(WindowIntent::Consumed)
        }
        (3, SwipeDirection::Up) if cfg.three_finger_swipe_up_maximize => {
            Some(WindowIntent::Maximize)
        }
        (3, SwipeDirection::Down) if cfg.three_finger_swipe_down_minimize => {
            Some(WindowIntent::Minimize)
        }
        (4, SwipeDirection::Left) if cfg.four_finger_swipe_window => {
            Some(WindowIntent::CycleFocus { forward: false })
        }
        (4, SwipeDirection::Right) if cfg.four_finger_swipe_window => {
            Some(WindowIntent::CycleFocus { forward: true })
        }
        (4, SwipeDirection::Up) if cfg.four_finger_swipe_up_fullscreen => {
            Some(WindowIntent::Fullscreen)
        }
        (4, SwipeDirection::Down) if cfg.four_finger_swipe_down_close => Some(WindowIntent::Close),
        _ => None,
    }
}

pub(crate) fn two_finger_touch_intent(
    deltas: [(f64, f64); 2],
    cfg: &GesturePolicy,
) -> Option<WindowIntent> {
    let first = SwipeDirection::from_delta(deltas[0].0, deltas[0].1, cfg.touch_swipe_threshold)?;
    let second = SwipeDirection::from_delta(deltas[1].0, deltas[1].1, cfg.touch_swipe_threshold)?;
    if first != second {
        return None;
    }
    match first {
        SwipeDirection::Left if cfg.touch_two_finger_swipe_window => {
            Some(WindowIntent::CycleFocus { forward: false })
        }
        SwipeDirection::Right if cfg.touch_two_finger_swipe_window => {
            Some(WindowIntent::CycleFocus { forward: true })
        }
        SwipeDirection::Down if cfg.touch_two_finger_swipe_down_minimize => {
            Some(WindowIntent::Minimize)
        }
        _ => None,
    }
}

pub(crate) fn three_finger_tap_intent(
    elapsed_ms: u64,
    moved: f64,
    cfg: &GesturePolicy,
) -> Option<WindowIntent> {
    if cfg.touch_three_finger_tap && elapsed_ms <= cfg.touch_tap_timeout_ms && moved < 20.0 {
        Some(WindowIntent::MiddleClick)
    } else {
        None
    }
}
