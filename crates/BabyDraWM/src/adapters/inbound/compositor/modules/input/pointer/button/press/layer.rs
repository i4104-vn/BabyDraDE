use super::super::focus;
use crate::adapters::inbound::compositor::modules::input::dispatch::dismiss_popups;
use crate::adapters::inbound::compositor::modules::input::pointer::button::ButtonContext;
use crate::adapters::inbound::compositor::modules::input::InputContext;
use smithay::wayland::shell::wlr_layer::Layer;

pub(super) fn handle<C: InputContext>(ctx: &mut ButtonContext<'_, C>) {
    let clicked_layer = ctx.state.layer_under(ctx.state.pointer_location());
    let is_top_or_overlay = matches!(clicked_layer, Some(Layer::Top) | Some(Layer::Overlay));
    let has_client_surface = ctx
        .state
        .surface_under(ctx.state.pointer_location())
        .is_some();

    focus::refresh(ctx);

    if !is_top_or_overlay {
        dismiss_popups(&*ctx.state);

        ctx.state.space().elements().for_each(|window| {
            window.set_activated(false);
            if let Some(toplevel) = window.toplevel() {
                toplevel.send_pending_configure();
            }
        });
        ctx.state.set_keyboard_focus(None, ctx.serial);
        ctx.state.update_active_window(None);
    }

    if !has_client_surface {
        ctx.consume();
    }
}
