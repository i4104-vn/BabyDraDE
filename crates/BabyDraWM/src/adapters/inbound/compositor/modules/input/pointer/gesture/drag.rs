use crate::adapters::inbound::compositor::modules::input::drag_core::{
    advance_window_drag, apply_window_resize,
};
use crate::adapters::inbound::compositor::modules::input::InputContext;
use smithay::{
    input::pointer::MotionEvent,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State as ToplevelState,
    utils::{Logical, Point, SERIAL_COUNTER},
};

pub(crate) fn handle_window_drag<C: InputContext>(
    state: &mut C,
    position: Point<f64, Logical>,
    time: u32,
) -> bool {
    if let Some(mut move_state) = state.move_state_mut().take() {
        if !state.pointer_pressed_buttons().contains(&move_state.button)
            && state.pointer_pressed_buttons().is_empty()
        {
            let under = state.surface_under(position);
            state.pointer_motion(
                under,
                &MotionEvent {
                    location: position,
                    serial: SERIAL_COUNTER.next_serial(),
                    time,
                },
            );
            state.pointer_frame();
            return true;
        }

        advance_window_drag(state, &mut move_state, position);
        *state.move_state_mut() = Some(move_state);
        return true;
    }
    false
}

pub(crate) fn handle_window_resize<C: InputContext>(
    state: &mut C,
    position: Point<f64, Logical>,
) -> bool {
    if let Some(resize_state) = state.resize_state_mut().take() {
        if !state
            .pointer_pressed_buttons()
            .contains(&resize_state.button)
            && state.pointer_pressed_buttons().is_empty()
        {
            if let Some(toplevel) = resize_state.window.toplevel() {
                toplevel.with_pending_state(|pending| {
                    pending.states.unset(ToplevelState::Resizing);
                });
                toplevel.send_configure();
            }
            return false;
        }

        apply_window_resize(state, &resize_state, position);
        *state.resize_state_mut() = Some(resize_state);
        return true;
    }
    false
}
