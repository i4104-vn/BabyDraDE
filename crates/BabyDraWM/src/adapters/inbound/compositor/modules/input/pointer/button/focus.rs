use super::ButtonContext;
use crate::adapters::inbound::compositor::modules::input::InputContext;
use smithay::{
    input::pointer::MotionEvent,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

fn update_focus<C: InputContext>(
    ctx: &mut ButtonContext<'_, C>,
    focus: Option<(WlSurface, Point<f64, Logical>)>,
) {
    ctx.state.pointer_motion(
        focus,
        &MotionEvent {
            location: ctx.state.pointer_location(),
            serial: ctx.serial,
            time: ctx.time,
        },
    );
    ctx.state.pointer_frame();
}

pub(super) fn refresh<C: InputContext>(ctx: &mut ButtonContext<'_, C>) {
    let under = ctx.state.surface_under(ctx.state.pointer_location());
    update_focus(ctx, under);
}

pub(super) fn clear<C: InputContext>(ctx: &mut ButtonContext<'_, C>) {
    update_focus(ctx, None);
}
