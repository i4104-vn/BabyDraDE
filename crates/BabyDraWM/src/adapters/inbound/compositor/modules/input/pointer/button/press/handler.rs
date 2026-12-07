use super::super::ButtonContext;
use super::{ui, window};
use crate::adapters::inbound::compositor::modules::input::InputContext;

pub(in crate::adapters::inbound::compositor::modules::input::pointer::button) fn press<
    C: InputContext,
>(
    ctx: &mut ButtonContext<'_, C>,
) {
    ctx.state
        .pointer_pressed_buttons_mut()
        .insert(ctx.button_code);

    if ui::switcher(ctx) {
        ctx.consume();
        return;
    }
    if ui::launcher(ctx) {
        ctx.consume();
        return;
    }
    if !ctx.state.pointer_is_grabbed() {
        window::pointer(ctx);
    }
}
