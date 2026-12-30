use super::super::InputContext;
use crate::adapters::inbound::compositor::modules::input::gestures::{
    is_compositor_swipe, should_start_scrub, touchpad_swipe_intent,
};
use crate::adapters::inbound::compositor::modules::input::{
    execute_window_intent, TrackpadSwipeBuffer,
};
use common::constants::SWIPE_THREE_FINGERS;
use smithay::{
    backend::input::{GestureBeginEvent, GestureEndEvent, InputBackend},
    input::pointer::{GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent},
    utils::{Point, SERIAL_COUNTER},
};

pub(crate) fn handle_swipe_begin<B, E>(state: &mut impl InputContext, event: &E)
where
    B: InputBackend,
    E: smithay::backend::input::GestureSwipeBeginEvent<B> + GestureBeginEvent<B>,
{
    let fingers = event.fingers();
    let time = event.time_msec();

    if is_compositor_swipe(fingers) {
        *state.trackpad_swipe_mut() = Some(TrackpadSwipeBuffer {
            fingers,
            time,
            total_delta: Point::from((0.0, 0.0)),
            updates: Vec::new(),
            scrubbing: false,
            scrub_start_x: 0.0,
            scrub_base_index: 0,
        });
        return;
    }

    if state.has_pointer() {
        state.gesture_swipe_begin(&GestureSwipeBeginEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time,
            fingers,
        });
    }
}

pub(crate) fn handle_swipe_update<B, E>(state: &mut impl InputContext, event: &E)
where
    B: InputBackend,
    E: smithay::backend::input::GestureSwipeUpdateEvent<B>,
{
    let delta = event.delta();
    let time = event.time_msec();

    if state.trackpad_swipe().is_some() {
        {
            if let Some(gesture) = state.trackpad_swipe_mut().as_mut() {
                gesture.total_delta.x += delta.x;
                gesture.total_delta.y += delta.y;
                gesture.updates.push((delta, time));
            }
        }

        let snapshot = state.trackpad_swipe().map(|gesture| {
            (
                gesture.fingers,
                gesture.scrubbing,
                gesture.total_delta.x,
                gesture.total_delta.y,
            )
        });
        if let Some((fingers, scrubbing, dx, dy)) = snapshot {
            if fingers == SWIPE_THREE_FINGERS
                && !scrubbing
                && should_start_scrub(dx, dy, state.gesture_config())
            {
                if let Some(base_index) = state.begin_switcher_scrub() {
                    if let Some(gesture) = state.trackpad_swipe_mut().as_mut() {
                        gesture.scrubbing = true;
                        gesture.scrub_start_x = dx;
                        gesture.scrub_base_index = base_index;
                    }
                }
            }

            let scrub = state.trackpad_swipe().map(|gesture| {
                (
                    gesture.scrubbing,
                    gesture.scrub_start_x,
                    gesture.scrub_base_index,
                    dx,
                )
            });
            if let Some((true, start_x, base_index, current_x)) = scrub {
                state.scrub_switcher(start_x, base_index, current_x);
            }
        }
        return;
    }

    if state.has_pointer() {
        state.gesture_swipe_update(&GestureSwipeUpdateEvent { time, delta });
    }
}

pub(crate) fn handle_swipe_end<B, E>(state: &mut impl InputContext, event: &E)
where
    B: InputBackend,
    E: smithay::backend::input::GestureSwipeEndEvent<B> + GestureEndEvent<B>,
{
    let time = event.time_msec();
    let cancelled = event.cancelled();

    match state.trackpad_swipe_mut().take() {
        Some(gesture) => {
            if gesture.scrubbing {
                state.commit_switcher_selection();
                return;
            }
            if !cancelled {
                let cfg = state.gesture_config().clone();
                let intent = touchpad_swipe_intent(
                    gesture.fingers,
                    (gesture.total_delta.x, gesture.total_delta.y),
                    &cfg,
                );
                if let Some(intent) = intent {
                    if execute_window_intent(state, intent) {
                        return;
                    }
                }
            }

            replay_swipe(state, gesture, cancelled, time);
        }
        None => {
            if state.has_pointer() {
                state.gesture_swipe_end(&GestureSwipeEndEvent {
                    serial: SERIAL_COUNTER.next_serial(),
                    time,
                    cancelled,
                });
            }
        }
    }
}

fn replay_swipe<C: InputContext>(
    state: &mut C,
    gesture: TrackpadSwipeBuffer,
    cancelled: bool,
    end_time: u32,
) {
    if !state.has_pointer() {
        return;
    }

    state.gesture_swipe_begin(&GestureSwipeBeginEvent {
        serial: SERIAL_COUNTER.next_serial(),
        time: gesture.time,
        fingers: gesture.fingers,
    });
    for (delta, time) in gesture.updates {
        state.gesture_swipe_update(&GestureSwipeUpdateEvent { time, delta });
    }
    state.gesture_swipe_end(&GestureSwipeEndEvent {
        serial: SERIAL_COUNTER.next_serial(),
        time: end_time,
        cancelled,
    });
}
