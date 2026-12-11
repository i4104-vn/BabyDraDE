use super::edge_pull::{edge_at, edge_swipe_intent, pull_for};
use crate::adapters::inbound::compositor::modules::input::gestures::{
    should_start_scrub, three_finger_tap_intent, two_finger_touch_intent, WindowIntent,
};
use crate::adapters::inbound::compositor::modules::input::InputContext;
use crate::adapters::inbound::compositor::modules::input::{execute_window_intent, TouchSlotData};
use crate::domain::GesturePolicy;
use common::constants::BTN_MIDDLE;
use smithay::{
    backend::input::TouchSlot,
    input::pointer::ButtonEvent,
    utils::{Logical, Point, SERIAL_COUNTER},
};

pub(crate) fn on_touch_down<C: InputContext>(
    state: &mut C,
    slot: TouchSlot,
    position: Point<f64, Logical>,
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

pub(crate) fn on_touch_motion<C: InputContext>(
    state: &mut C,
    slot: TouchSlot,
    position: Point<f64, Logical>,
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
    if snapshot.len() < 3 {
        return;
    }

    let first = &snapshot[..3];
    let start_x = first.iter().map(|v| v.0.x).sum::<f64>() / 3.0;
    let current_x = first.iter().map(|v| v.1.x).sum::<f64>() / 3.0;
    let start_y = first.iter().map(|v| v.0.y).sum::<f64>() / 3.0;
    let current_y = first.iter().map(|v| v.1.y).sum::<f64>() / 3.0;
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
            all_tap.then_some(WindowIntent::MiddleClick)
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
