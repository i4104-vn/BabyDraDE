use crate::modules::input::InputContext;

use super::ButtonContext;

mod layer;
mod ui;
mod window;

pub(super) fn press<C: InputContext>(ctx: &mut ButtonContext<'_, C>) {
    ctx.state
        .pointer_pressed_buttons_mut()
        .insert(ctx.button_code);

    if ui::shell(ctx) {
        ctx.consume();
        return;
    }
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
