use super::{ime, shortcuts, window};
use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::input::keyboard::shortcuts::execute_action;
use crate::adapters::inbound::compositor::modules::wayland::protocols::layer_shell;
use crate::adapters::inbound::compositor::ports::SystemActions;
use crate::adapters::inbound::ipc::{
    Message, MessageId, PointerState, ProtocolError, Request, Response,
};
use smithay::{input::pointer::CursorIcon, utils::SERIAL_COUNTER};

pub(crate) fn dispatch(message: Message, state: &mut BabydraState) {
    let response = match message.decode::<Request>() {
        Ok(request) => handle(message.id, request, state),
        Err(_) => Response::Error {
            request_id: message.id,
            error: ProtocolError::Failed("invalid request payload".into()),
        },
    };
    if let Err(error) = state.bus.respond(&message, &response) {
        tracing::warn!("failed to send protocol response: {error}");
    }
}

fn handle(id: MessageId, request: Request, state: &mut BabydraState) -> Response {
    match request {
        Request::PointerControl {
            state: pointer_state,
            position,
        } => {
            apply_pointer_state(state, pointer_state, position);
            Response::Ok { request_id: id }
        }
        Request::WindowAction { action } => window::handle_window(id, action, state),
        Request::CloseTargeted { target } => window::handle_close_targeted(id, target, state),
        Request::ShortcutRegister { owner, binding } => {
            shortcuts::register_shortcut(id, owner, binding, state)
        }
        Request::ShortcutUnregister {
            owner,
            id: binding_id,
        } => shortcuts::unregister_shortcut(id, owner, binding_id, state),
        Request::ShortcutList => shortcuts::list_shortcuts(id, state),
        Request::RunCommand { command } => {
            state.launch_command(command);
            Response::Ok { request_id: id }
        }
        Request::SystemAction { target } => handle_system(id, target, state),
        Request::ImeSetLanguage { language } => ime::handle_ime_set_language(id, language, state),
        Request::ImeSetMethod { method } => ime::handle_ime_set_method(id, method, state),
        Request::ImeSetCharset { charset } => ime::handle_ime_set_charset(id, charset, state),
        Request::LockTransition { exiting } => {
            if exiting {
                layer_shell::trigger_lock_exit(state);
            }
            Response::Ok { request_id: id }
        }
        Request::Ping => Response::Ok { request_id: id },
    }
}

fn apply_pointer_state(
    state: &mut BabydraState,
    pointer_state: PointerState,
    position: Option<(f64, f64)>,
) {
    if let Some((mut x, mut y)) = position {
        if let Some(output) = state.windows.space.outputs().next().cloned() {
            if let Some(geo) = state.windows.space.output_geometry(&output) {
                x = x.clamp(geo.loc.x as f64, (geo.loc.x + geo.size.w) as f64);
                y = y.clamp(geo.loc.y as f64, (geo.loc.y + geo.size.h) as f64);
            }
        }
        let target = smithay::utils::Point::from((x, y));
        state.input.pointer_location = target;
        if let Some(pointer) = state.wayland.seat.seat.get_pointer() {
            let under = state.surface_under(target);
            pointer.motion(
                state,
                under,
                &smithay::input::pointer::MotionEvent {
                    location: target,
                    serial: SERIAL_COUNTER.next_serial(),
                    time: 0,
                },
            );
            pointer.frame(state);
        }
    }

    match pointer_state {
        PointerState::HiddenLocked => {
            state.input.pointer_input_locked = true;
            state.input.cursor_visible = false;
            state.input.forced_cursor = None;
        }
        PointerState::Loading => {
            state.input.pointer_input_locked = false;
            state.input.cursor_visible = true;
            state.input.forced_cursor = Some(CursorIcon::Wait);
        }
        PointerState::Normal => {
            state.input.pointer_input_locked = false;
            state.input.cursor_visible = true;
            state.input.forced_cursor = None;
            state.input.cursor_icon = CursorIcon::Default;
        }
    }
}

fn handle_system(
    id: MessageId,
    target: common::ShortcutTarget,
    state: &mut BabydraState,
) -> Response {
    match target {
        common::ShortcutTarget::Command(command) => state.launch_command(command),
        common::ShortcutTarget::Action(action) => {
            execute_action(state, action, SERIAL_COUNTER.next_serial())
        }
    }
    Response::Ok { request_id: id }
}
