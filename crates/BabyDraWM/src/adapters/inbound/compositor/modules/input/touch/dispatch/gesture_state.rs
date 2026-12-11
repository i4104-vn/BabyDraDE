use crate::adapters::inbound::compositor::modules::input::InputContext;
use smithay::backend::input::TouchSlot;

pub(super) fn begin_contact<C: InputContext>(state: &mut C, slot: TouchSlot) {
    state.touch_slots_mut().insert(slot);
}

pub(super) fn end_contact<C: InputContext>(state: &mut C, slot: TouchSlot) {
    state.touch_slots_mut().remove(&slot);
}

pub(super) fn no_contacts<C: InputContext>(state: &C) -> bool {
    state.touch_slots().is_empty()
}

pub(super) fn finish_interactions<C: InputContext>(state: &mut C) {
    if let Some(move_state) = state.move_state_mut().take() {
        if move_state.has_dragged {
            if let Some(toplevel) = move_state.window.toplevel() {
                toplevel.send_configure();
            }
        }
    }
    if let Some(resize_state) = state.resize_state_mut().take() {
        if let Some(toplevel) = resize_state.window.toplevel() {
            toplevel.with_pending_state(|state| {
                state.states.unset(
                    smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State::Resizing,
                );
            });
            toplevel.send_configure();
        }
    }
}
