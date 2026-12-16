use super::super::focus;
use super::layer;
use crate::adapters::inbound::compositor::modules::input::dispatch::{
    dismiss_popups, raise_and_focus,
};
use crate::adapters::inbound::compositor::modules::input::pointer::button::ButtonContext;
use crate::adapters::inbound::compositor::modules::input::{InputContext, MoveState, ResizeState};
use common::Action;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge;

pub(super) fn pointer<C: InputContext>(ctx: &mut ButtonContext<'_, C>) {
    if ctx.button_code == common::BTN_LEFT {
        if let Some((window, loc, edge)) =
            ctx.state.window_border_under(ctx.state.pointer_location())
        {
            raise_and_focus(&mut *ctx.state, &window, ctx.serial, true);
            ctx.state.update_active_window(Some(&window));
            focus::clear(ctx);
            ctx.consume();
            let size = window.geometry().size;
            *ctx.state.move_state_mut() = None;
            *ctx.state.resize_state_mut() = Some(ResizeState {
                window,
                initial_window_location: loc,
                initial_window_size: size,
                initial_pointer_location: ctx.state.pointer_location(),
                edges: edge,
                button: ctx.button_code,
            });
            return;
        }
    }

    if let Some((window, location)) = ctx.state.window_under(ctx.state.pointer_location()) {
        dismiss_popups(&*ctx.state);
        raise_and_focus(&mut *ctx.state, &window, ctx.serial, true);
        ctx.state.update_active_window(Some(&window));

        if let Some(action) =
            ctx.state
                .titlebar_action(&window, location, ctx.state.pointer_location())
        {
            focus::clear(ctx);
            ctx.consume();
            match action {
                Action::Close => {
                    *ctx.state.last_titlebar_click_mut() = None;
                    ctx.state.close_window(&window);
                }
                Action::Minimize => {
                    *ctx.state.last_titlebar_click_mut() = None;
                    ctx.state.minimize_window(&window);
                }
                Action::Maximize => {
                    *ctx.state.last_titlebar_click_mut() = None;
                    ctx.state.toggle_maximize(&window);
                }
                Action::Move => {
                    let now = std::time::Instant::now();
                    let is_double_click = if let Some((last_time, last_pos, ref last_win)) =
                        ctx.state.last_titlebar_click_mut().take()
                    {
                        let elapsed = now.duration_since(last_time).as_millis();
                        let dx = ctx.state.pointer_location().x - last_pos.x;
                        let dy = ctx.state.pointer_location().y - last_pos.y;
                        last_win == &window
                            && elapsed <= common::DOUBLE_CLICK_TIMEOUT_MS
                            && (dx * dx + dy * dy) <= common::DOUBLE_CLICK_DISTANCE_SQ
                    } else {
                        false
                    };

                    if is_double_click {
                        ctx.state.toggle_maximize(&window);
                    } else {
                        *ctx.state.last_titlebar_click_mut() =
                            Some((now, ctx.state.pointer_location(), window.clone()));
                        *ctx.state.resize_state_mut() = None;
                        *ctx.state.move_state_mut() = Some(MoveState {
                            window: window.clone(),
                            initial_window_location: location,
                            initial_pointer_location: ctx.state.pointer_location(),
                            has_dragged: false,
                            button: ctx.button_code,
                        });
                    }
                }
            }
            return;
        }

        *ctx.state.last_titlebar_click_mut() = None;

        let mods = ctx.state.keyboard_modifiers();
        if mods.logo {
            focus::clear(ctx);
            ctx.consume();
            if ctx.button_code == common::BTN_RIGHT {
                let size = window.geometry().size;
                *ctx.state.move_state_mut() = None;
                *ctx.state.resize_state_mut() = Some(ResizeState {
                    window: window.clone(),
                    initial_window_location: location,
                    initial_window_size: size,
                    initial_pointer_location: ctx.state.pointer_location(),
                    edges: ResizeEdge::BottomRight,
                    button: ctx.button_code,
                });
            } else {
                *ctx.state.resize_state_mut() = None;
                *ctx.state.move_state_mut() = Some(MoveState {
                    window: window.clone(),
                    initial_window_location: location,
                    initial_pointer_location: ctx.state.pointer_location(),
                    has_dragged: false,
                    button: ctx.button_code,
                });
            }
        } else {
            focus::refresh(ctx);
        }
    } else {
        layer::handle(ctx);
    }
}
