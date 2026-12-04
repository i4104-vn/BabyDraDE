use crate::modules::input::InputContext;

use crate::modules::input::pointer::button::ButtonContext;

pub(super) fn shell<C: InputContext>(ctx: &mut ButtonContext<'_, C>) -> bool {
    ctx.state
        .shell_pointer_button(ctx.state.pointer_location(), ctx.button_code)
}

pub(super) fn switcher<C: InputContext>(ctx: &mut ButtonContext<'_, C>) -> bool {
    if ctx.state.switcher_is_active() {
        let px = ctx.state.pointer_location().x;
        let py = ctx.state.pointer_location().y;

        if let Some(clicked_idx) = ctx.state.switcher_index_at((px, py), 0.0) {
            if let Some(window) = ctx.state.switcher_window_at(clicked_idx) {
                ctx.state.unminimize_window(&window);
                crate::modules::input::keyboard::focus::focus_window(ctx.state, window, ctx.serial);
            }
            ctx.state.switcher_begin_close();
            return true;
        }
    }
    false
}

pub(super) fn launcher<C: InputContext>(ctx: &mut ButtonContext<'_, C>) -> bool {
    if ctx.button_code == common::BTN_LEFT
        && !ctx.state.pointer_is_grabbed()
        && ctx
            .state
            .launcher_search_click(ctx.state.pointer_location())
    {
        return true;
    }

    if !ctx.state.switcher_is_active()
        && ctx.button_code == common::BTN_LEFT
        && !ctx.state.pointer_is_grabbed()
    {
        if let Some(index) = ctx.state.launcher_index_at(ctx.state.pointer_location()) {
            ctx.state.launcher_launch(index);
            return true;
        }
        if ctx.state.launcher_is_visible() {
            ctx.state.launcher_toggle();
        }
    }
    false
}
