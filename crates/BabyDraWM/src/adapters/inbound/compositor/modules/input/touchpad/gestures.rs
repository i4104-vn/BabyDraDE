use super::super::InputContext;
use smithay::{
    backend::input::{GestureBeginEvent, GestureEndEvent, InputBackend},
    input::pointer::{
        GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent,
        GesturePinchUpdateEvent,
    },
    utils::SERIAL_COUNTER,
};

pub(crate) fn handle_pinch_begin<B, E>(state: &mut impl InputContext, event: &E)
where
    B: InputBackend,
    E: smithay::backend::input::GesturePinchBeginEvent<B> + GestureBeginEvent<B>,
{
    if state.has_pointer() {
        state.gesture_pinch_begin(&GesturePinchBeginEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: event.time_msec(),
            fingers: event.fingers(),
        });
    }
}

pub(crate) fn handle_pinch_update<B, E>(state: &mut impl InputContext, event: &E)
where
    B: InputBackend,
    E: smithay::backend::input::GesturePinchUpdateEvent<B>,
{
    if state.has_pointer() {
        state.gesture_pinch_update(&GesturePinchUpdateEvent {
            time: event.time_msec(),
            delta: event.delta(),
            scale: event.scale(),
            rotation: event.rotation(),
        });
    }
}

pub(crate) fn handle_pinch_end<B, E>(state: &mut impl InputContext, event: &E)
where
    B: InputBackend,
    E: smithay::backend::input::GesturePinchEndEvent<B> + GestureEndEvent<B>,
{
    if state.has_pointer() {
        state.gesture_pinch_end(&GesturePinchEndEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: event.time_msec(),
            cancelled: event.cancelled(),
        });
    }
}

pub(crate) fn handle_hold_begin<B, E>(state: &mut impl InputContext, event: &E)
where
    B: InputBackend,
    E: smithay::backend::input::GestureHoldBeginEvent<B> + GestureBeginEvent<B>,
{
    if state.has_pointer() {
        state.gesture_hold_begin(&GestureHoldBeginEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: event.time_msec(),
            fingers: event.fingers(),
        });
    }
}

pub(crate) fn handle_hold_end<B, E>(state: &mut impl InputContext, event: &E)
where
    B: InputBackend,
    E: smithay::backend::input::GestureHoldEndEvent<B> + GestureEndEvent<B>,
{
    if state.has_pointer() {
        state.gesture_hold_end(&GestureHoldEndEvent {
            serial: SERIAL_COUNTER.next_serial(),
            time: event.time_msec(),
            cancelled: event.cancelled(),
        });
    }
}
