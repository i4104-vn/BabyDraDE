use crate::adapters::inbound::compositor::modules::input::drag_core::{
    advance_window_drag, apply_window_resize,
};
use crate::adapters::inbound::compositor::modules::input::InputContext;
use smithay::utils::{Logical, Point};

pub(crate) fn handle_touch_drag<C: InputContext>(
    state: &mut C,
    position: Point<f64, Logical>,
) -> bool {
    if let Some(mut move_state) = state.move_state_mut().take() {
        advance_window_drag(state, &mut move_state, position);
        *state.move_state_mut() = Some(move_state);
        return true;
    }
    false
}

pub(crate) fn handle_touch_resize<C: InputContext>(
    state: &mut C,
    position: Point<f64, Logical>,
) -> bool {
    if let Some(resize_state) = state.resize_state_mut().take() {
        apply_window_resize(state, &resize_state, position);
        *state.resize_state_mut() = Some(resize_state);
        return true;
    }
    false
}
