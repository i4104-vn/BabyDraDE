use crate::adapters::inbound::compositor::modules::input::gestures::{
    should_start_scrub, three_finger_tap_intent, two_finger_touch_intent, WindowIntent,
};
use crate::adapters::inbound::compositor::modules::input::InputContext;
use crate::adapters::inbound::compositor::modules::input::{
    execute_window_intent, TouchEdge, TouchSlotData,
};
use crate::domain::GesturePolicy;
use common::constants::{BTN_MIDDLE, TOUCH_EDGE_SWIPE_ZONE};
use smithay::{
    backend::input::TouchSlot,
    input::pointer::ButtonEvent,
    utils::{Logical, Point, SERIAL_COUNTER},
};

pub(crate) fn on_touch_down<C: InputContext>(
    state: &mut C,
    slot: TouchSlot,
    position: Point<f64, smithay::utils::Logical>,
    time_ms: u64,
) {
    state.touch_gesture_mut().consumed = false;
    state.touch_gesture_mut().scrubbing = false;
    let edge = edge_at(state, position);
    state.touch_gesture_mut().slots.insert(
        slot,
        TouchSlotData {
            start: position,
            current: position,
            start_time_ms: time_ms,
            edge,
            max_pull: 0.0,
        },
    );
}

fn edge_at<C: InputContext>(state: &C, position: Point<f64, Logical>) -> Option<TouchEdge> {
    let output = state.space().outputs().next()?;
    let geo = state.space().output_geometry(output)?;
    let left = geo.loc.x as f64;
    let top = geo.loc.y as f64;
    let right = (geo.loc.x + geo.size.w) as f64;
    let bottom = (geo.loc.y + geo.size.h) as f64;

    if position.x >= left && position.x <= right && position.y >= bottom - TOUCH_EDGE_SWIPE_ZONE {
        return Some(TouchEdge::Bottom);
    }
    if position.y >= top && position.y <= bottom && position.x <= left + TOUCH_EDGE_SWIPE_ZONE {
        return Some(TouchEdge::Left);
    }
    if position.y >= top && position.y <= bottom && position.x >= right - TOUCH_EDGE_SWIPE_ZONE {
        return Some(TouchEdge::Right);
    }
    None
}

const EDGE_CANCEL_ZONE: f64 = 24.0;
const RETREAT_CANCEL_RATIO: f64 = 0.6;

fn pull_for(
    edge: Option<TouchEdge>,
    start: Point<f64, Logical>,
    current: Point<f64, Logical>,
) -> f64 {
    match edge {
        Some(TouchEdge::Left) => current.x - start.x,
        Some(TouchEdge::Right) => start.x - current.x,
        Some(TouchEdge::Bottom) => start.y - current.y,
        None => 0.0,
    }
}

fn edge_distance<C: InputContext>(
    state: &C,
    position: Point<f64, Logical>,
    edge: TouchEdge,
) -> f64 {
    let Some(output) = state.space().outputs().next() else {
        return f64::INFINITY;
    };
    let Some(geo) = state.space().output_geometry(output) else {
        return f64::INFINITY;
    };
    match edge {
        TouchEdge::Left => position.x - geo.loc.x as f64,
        TouchEdge::Right => (geo.loc.x + geo.size.w) as f64 - position.x,
        TouchEdge::Bottom => (geo.loc.y + geo.size.h) as f64 - position.y,
    }
}

/// Decide the intent from the released position, cancelling when the finger
/// was pulled back towards the edge instead of away from it.
fn edge_intent(
    data: &TouchSlotData,
    threshold: f64,
    distance_to_edge: f64,
) -> Option<WindowIntent> {
    let pull = pull_for(data.edge, data.start, data.current);
    if distance_to_edge <= EDGE_CANCEL_ZONE
        || pull < threshold
        || pull < data.max_pull * RETREAT_CANCEL_RATIO
    {
        return None;
    }

    let dx = data.current.x - data.start.x;
    let dy = data.current.y - data.start.y;
    match data.edge? {
        TouchEdge::Bottom if dx.abs() * 2.0 < pull => Some(WindowIntent::ShowDesktop),
        TouchEdge::Left if dy.abs() * 2.0 < pull => Some(WindowIntent::OpenLauncher),
        TouchEdge::Right if dy.abs() * 2.0 < pull => Some(WindowIntent::Back),
        _ => None,
    }
}

fn edge_swipe_intent<C: InputContext>(
    state: &C,
    slot: TouchSlot,
    threshold: f64,
) -> Option<WindowIntent> {
    let data = state.touch_gesture().slots.get(&slot)?;
    let edge = data.edge?;
    let distance = edge_distance(state, data.current, edge);
    edge_intent(data, threshold, distance)
}

pub(crate) fn on_touch_motion<C: InputContext>(
    state: &mut C,
    slot: TouchSlot,
    position: Point<f64, smithay::utils::Logical>,
) {
    if let Some(data) = state.touch_gesture_mut().slots.get_mut(&slot) {
        data.current = position;
        let pull = pull_for(data.edge, data.start, position);
        data.max_pull = data.max_pull.max(pull);
    }

    let mut snapshot: Vec<_> = state
        .touch_gesture()
        .slots
        .values()
        .map(|data| (data.start, data.current))
        .collect();
    snapshot.sort_by(|a, b| {
        a.0.x
            .total_cmp(&b.0.x)
            .then(a.0.y.total_cmp(&b.0.y))
            .then(a.1.x.total_cmp(&b.1.x))
            .then(a.1.y.total_cmp(&b.1.y))
    });
    if snapshot.len() >= 3 {
        let (start_x, current_x, start_y, current_y) = {
            let first = &snapshot[..3];
            (
                first.iter().map(|v| v.0.x).sum::<f64>() / 3.0,
                first.iter().map(|v| v.1.x).sum::<f64>() / 3.0,
                first.iter().map(|v| v.0.y).sum::<f64>() / 3.0,
                first.iter().map(|v| v.1.y).sum::<f64>() / 3.0,
            )
        };
        let dx = current_x - start_x;
        let dy = current_y - start_y;
        let scrubbing = state.touch_gesture().scrubbing;
        if !scrubbing && should_start_scrub(dx, dy, state.gesture_config()) {
            if let Some(base_index) = state.begin_switcher_scrub() {
                state.touch_gesture_mut().scrubbing = true;
                state.touch_gesture_mut().scrub_start_x = start_x;
                state.touch_gesture_mut().scrub_base_index = base_index;
            }
        }
        if state.touch_gesture().scrubbing {
            let start_x = state.touch_gesture().scrub_start_x;
            let base_index = state.touch_gesture().scrub_base_index;
            state.scrub_switcher(start_x, base_index, current_x);
        }
    }
}

pub(crate) fn on_touch_up<C: InputContext>(state: &mut C, slot: TouchSlot, time_ms: u64) {
    let n = state.touch_gesture().slots.len();
    let scrubbing = state.touch_gesture().scrubbing;
    if scrubbing {
        state.commit_switcher_selection();
    }
    let consumed = state.touch_gesture().consumed || scrubbing;

    if !consumed {
        let cfg = state.gesture_config().clone();
        if n == 1 {
            if let Some(intent) = edge_swipe_intent(state, slot, cfg.touch_swipe_threshold) {
                if execute_window_intent(state, intent) {
                    state.touch_gesture_mut().consumed = true;
                }
            }
        } else if n >= 2 {
            let _ = try_fire_touch_gesture(state, n, time_ms, &cfg);
        }
    }

    state.touch_gesture_mut().slots.remove(&slot);

    if state.touch_gesture().slots.is_empty() {
        state.touch_gesture_mut().consumed = false;
        state.touch_gesture_mut().scrubbing = false;
    }
}

fn try_fire_touch_gesture<C: InputContext>(
    state: &mut C,
    finger_count: usize,
    time_ms: u64,
    cfg: &GesturePolicy,
) -> bool {
    let intent = match finger_count {
        2 => {
            let mut slots: Vec<_> = state.touch_gesture().slots.values().cloned().collect();
            slots.sort_by(|a, b| {
                a.start_time_ms.cmp(&b.start_time_ms).then(
                    a.start
                        .x
                        .total_cmp(&b.start.x)
                        .then(a.start.y.total_cmp(&b.start.y)),
                )
            });
            if slots.len() < 2 {
                return false;
            }
            let first = slots[0].current - slots[0].start;
            let second = slots[1].current - slots[1].start;
            two_finger_touch_intent([(first.x, first.y), (second.x, second.y)], cfg)
        }
        3 => {
            let slots: Vec<_> = state.touch_gesture().slots.values().cloned().collect();
            if slots.len() < 3 {
                return false;
            }
            let all_tap = slots.iter().all(|slot| {
                let elapsed = time_ms.saturating_sub(slot.start_time_ms);
                let delta = slot.current - slot.start;
                three_finger_tap_intent(elapsed, delta.x.hypot(delta.y), cfg).is_some()
            });
            if all_tap {
                Some(WindowIntent::MiddleClick)
            } else {
                None
            }
        }
        _ => None,
    };

    let Some(intent) = intent else {
        return false;
    };
    let fired = if intent == WindowIntent::MiddleClick {
        synthesize_middle_click(state, time_ms)
    } else {
        execute_window_intent(state, intent)
    };
    if fired {
        state.touch_gesture_mut().consumed = true;
    }
    fired
}

fn synthesize_middle_click<C: InputContext>(state: &mut C, time_ms: u64) -> bool {
    if !state.has_pointer() {
        return false;
    }
    state.pointer_button(&ButtonEvent {
        serial: SERIAL_COUNTER.next_serial(),
        time: time_ms as u32,
        button: BTN_MIDDLE,
        state: smithay::backend::input::ButtonState::Pressed,
    });
    state.pointer_button(&ButtonEvent {
        serial: SERIAL_COUNTER.next_serial(),
        time: time_ms as u32,
        button: BTN_MIDDLE,
        state: smithay::backend::input::ButtonState::Released,
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(
        edge: Option<TouchEdge>,
        start: (f64, f64),
        current: (f64, f64),
        max_pull: f64,
    ) -> TouchSlotData {
        TouchSlotData {
            start: Point::from(start),
            current: Point::from(current),
            start_time_ms: 0,
            edge,
            max_pull,
        }
    }

    #[test]
    fn left_edge_pull_opens_the_launcher() {
        let data = slot(Some(TouchEdge::Left), (5.0, 300.0), (200.0, 305.0), 195.0);
        assert_eq!(
            edge_intent(&data, 120.0, 195.0),
            Some(WindowIntent::OpenLauncher)
        );
    }

    #[test]
    fn right_edge_pull_goes_back() {
        let data = slot(
            Some(TouchEdge::Right),
            (1900.0, 300.0),
            (1700.0, 305.0),
            200.0,
        );
        assert_eq!(edge_intent(&data, 120.0, 195.0), Some(WindowIntent::Back));
    }

    #[test]
    fn bottom_edge_pull_shows_the_desktop() {
        let data = slot(
            Some(TouchEdge::Bottom),
            (800.0, 1070.0),
            (805.0, 870.0),
            200.0,
        );
        assert_eq!(
            edge_intent(&data, 120.0, 195.0),
            Some(WindowIntent::ShowDesktop)
        );
    }

    #[test]
    fn edge_intent_cancels_when_finger_returns_to_the_edge() {
        let data = slot(Some(TouchEdge::Left), (5.0, 300.0), (10.0, 300.0), 220.0);
        assert_eq!(edge_intent(&data, 120.0, 10.0), None);
    }

    #[test]
    fn edge_intent_cancels_after_a_large_retreat() {
        let data = slot(Some(TouchEdge::Left), (5.0, 300.0), (130.0, 300.0), 300.0);
        assert_eq!(edge_intent(&data, 120.0, 130.0), None);
    }
}
