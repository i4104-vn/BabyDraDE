use crate::adapters::inbound::compositor::modules::input::pointer::button::{focus, ButtonContext};
use crate::adapters::inbound::compositor::modules::input::InputContext;

pub(super) fn release<C: InputContext>(ctx: &mut ButtonContext<'_, C>) {
    ctx.state
        .pointer_pressed_buttons_mut()
        .remove(&ctx.button_code);

    let mut compositor_interaction = false;

    if let Some(resize_state) = ctx.state.resize_state_mut().take() {
        if let Some(toplevel) = resize_state.window.toplevel() {
            toplevel.with_pending_state(|state| {
                        state.states.unset(
                            smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State::Resizing,
                        );
                    });
            toplevel.send_configure();
        }
        compositor_interaction = true;
    }

    if let Some(move_state) = ctx.state.move_state_mut().take() {
        if move_state.has_dragged {
            if let Some(toplevel) = move_state.window.toplevel() {
                toplevel.send_configure();
            }
        }
        compositor_interaction = true;
    }

    if compositor_interaction {
        focus::clear(ctx);
        ctx.consume();
    }
}
