use super::release;
use crate::adapters::inbound::compositor::modules::input::pointer::button::{press, ButtonContext};
use crate::adapters::inbound::compositor::modules::input::InputContext;
use common::enums::CursorVisibility;
use smithay::{
    backend::input::{ButtonState, InputBackend, PointerButtonEvent},
    input::pointer::ButtonEvent,
    utils::SERIAL_COUNTER,
};

pub(crate) fn handle_pointer_button<B: InputBackend, P: PointerButtonEvent<B>>(
    state: &mut impl InputContext,
    event: &P,
) {
    state.set_cursor_visible(CursorVisibility::Visible);
    let serial = SERIAL_COUNTER.next_serial();
    let button_code = event.button_code();
    let time = event.time_msec();
    let mut ctx = ButtonContext::new(state, serial, button_code, time);

    match event.state() {
        ButtonState::Pressed => press::press(&mut ctx),
        ButtonState::Released => release::release(&mut ctx),
    }

    if ctx.should_forward() {
        ctx.state.pointer_button(&ButtonEvent {
            button: ctx.button_code,
            state: event.state(),
            serial: ctx.serial,
            time: ctx.time,
        });
    }
    ctx.state.pointer_frame();
}
