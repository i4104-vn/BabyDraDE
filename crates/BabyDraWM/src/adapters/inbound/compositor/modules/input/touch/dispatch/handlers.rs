use super::{gesture_state, overlay, window_touch};
use crate::adapters::inbound::compositor::modules::input::touch::gesture::{
    on_touch_down, on_touch_motion, on_touch_up,
};
use crate::adapters::inbound::compositor::modules::input::{
    touch::drag, transform_absolute_position, InputContext,
};
use common::enums::CursorVisibility;
use smithay::{
    backend::input::{
        InputBackend, TouchCancelEvent, TouchDownEvent, TouchFrameEvent, TouchMotionEvent,
        TouchUpEvent,
    },
    input::touch::{DownEvent, MotionEvent, UpEvent},
    utils::SERIAL_COUNTER,
};

/// Starts a contact, updates focus, and routes it to an overlay, window action, or client surface.
pub(crate) fn handle_touch_down<B: InputBackend, T: TouchDownEvent<B>>(
    state: &mut impl InputContext,
    event: &T,
) {
    let Some(position) = transform_absolute_position(state, event, true) else {
        return;
    };

    state.set_pointer_location(position);
    state.set_cursor_visible(CursorVisibility::Hidden);
    gesture_state::begin_contact(state, event.slot());

    if overlay::handle_overlay_touch_down(state, event.slot(), position) {
        return;
    }

    on_touch_down(state, event.slot(), position, u64::from(event.time_msec()));

    if window_touch::handle_window_touch_down(state, position) {
        return;
    }

    let serial = SERIAL_COUNTER.next_serial();
    let under = state.surface_under(position);
    state.touch_down(
        under,
        &DownEvent {
            slot: event.slot(),
            location: position,
            serial,
            time: event.time_msec(),
        },
    );
    state.touch_frame();
}

/// Tracks motion and forwards it through overlay, resize, drag, or the focused client surface.
pub(crate) fn handle_touch_motion<B: InputBackend, T: TouchMotionEvent<B>>(
    state: &mut impl InputContext,
    event: &T,
) {
    let Some(position) = transform_absolute_position(state, event, true) else {
        return;
    };

    state.set_pointer_location(position);
    state.set_cursor_visible(CursorVisibility::Hidden);

    on_touch_motion(state, event.slot(), position);

    if overlay::handle_overlay_motion(state, event.slot(), position) {
        return;
    }

    if drag::handle_touch_resize(state, position) {
        return;
    }

    if drag::handle_touch_drag(state, position) {
        return;
    }

    let under = state.surface_under(position);
    state.touch_motion(
        under,
        &MotionEvent {
            slot: event.slot(),
            location: position,
            time: event.time_msec(),
        },
    );
    state.touch_frame();
}

/// Ends a contact, finalizing gestures when no contacts remain, then forwards the release.
pub(crate) fn handle_touch_up<B: InputBackend, T: TouchUpEvent<B>>(
    state: &mut impl InputContext,
    event: &T,
) {
    on_touch_up(state, event.slot(), u64::from(event.time_msec()));

    gesture_state::end_contact(state, event.slot());

    if overlay::handle_overlay_up(state, event.slot()) {
        return;
    }

    if gesture_state::no_contacts(state) {
        gesture_state::finish_interactions(state);
    }

    let serial = SERIAL_COUNTER.next_serial();
    state.touch_up(&UpEvent {
        slot: event.slot(),
        serial,
        time: event.time_msec(),
    });
    state.touch_frame();
}

/// Cancels a contact and finalizes gestures when it was the last active one.
pub(crate) fn handle_touch_cancel<B: InputBackend, T: TouchCancelEvent<B>>(
    state: &mut impl InputContext,
    event: &T,
) {
    gesture_state::end_contact(state, event.slot());

    if overlay::handle_overlay_cancel(state, event.slot()) {
        return;
    }

    if gesture_state::no_contacts(state) {
        gesture_state::finish_interactions(state);
    }

    state.touch_cancel();
    state.touch_frame();
}

/// Marks the end of a batch of touch events.
pub(crate) fn handle_touch_frame<B: InputBackend, T: TouchFrameEvent<B>>(
    state: &mut impl InputContext,
    _event: T,
) {
    state.touch_frame();
}
