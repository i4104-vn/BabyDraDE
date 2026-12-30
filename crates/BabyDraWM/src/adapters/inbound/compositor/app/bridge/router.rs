use super::{ime, window};
use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::input::keyboard::shortcuts::execute_action;
use crate::adapters::inbound::compositor::modules::wayland::protocols::layer_shell;
use crate::adapters::inbound::compositor::ports::SystemActions;
use crate::adapters::inbound::ipc::{Message, MessageId, ProtocolError, Request, Response};
use smithay::utils::SERIAL_COUNTER;

pub(crate) fn dispatch(message: &Message, state: &mut BabydraState) {
    let response = match message.decode::<Request>() {
        Ok(request) => handle(message.id, request, state),
        Err(_) => Response::Error {
            request_id: message.id,
            error: ProtocolError::Failed("invalid request payload".into()),
        },
    };
    if let Err(error) = state.bus.respond(message, &response) {
        tracing::warn!("failed to send protocol response: {error}");
    }
}

fn handle(id: MessageId, request: Request, state: &mut BabydraState) -> Response {
    match request {
        Request::PointerControl {
            state: pointer_state,
            position,
        } => {
            window::apply_pointer_state(state, pointer_state, position);
            Response::Ok { request_id: id }
        }
        Request::WindowAction { action } => {
            BabydraState::handle_window_action(state, action);
            Response::Ok { request_id: id }
        }
        Request::CloseTargeted { target } => window::handle_close_targeted(id, target, state),
        Request::ActivateTargeted { target } => window::handle_activate_targeted(id, target, state),
        Request::CloseAllByApp { app_id } => window::handle_close_all_by_app(id, app_id, state),
        Request::ShortcutRegister { owner, binding } => {
            register_shortcut(id, &owner, &binding, state)
        }
        Request::ShortcutUnregister {
            owner,
            id: binding_id,
        } => unregister_shortcut(id, &owner, &binding_id, state),
        Request::ShortcutList => list_shortcuts(id, state),
        Request::RunCommand { command } => {
            state.launch_command(&command);
            Response::Ok { request_id: id }
        }
        Request::SystemAction { target } => handle_system(id, target, state),
        Request::ImeSetLanguage { language } => ime::handle_ime_set_language(id, &language, state),
        Request::ImeSetMethod { method } => ime::handle_ime_set_method(id, &method, state),
        Request::ImeSetCharset { charset } => ime::handle_ime_set_charset(id, &charset, state),
        Request::LockTransition { exiting } => {
            if exiting {
                layer_shell::trigger_lock_exit(state);
            }
            Response::Ok { request_id: id }
        }
        Request::ActiveWindow => window::active_window_response(id, state),
        Request::WindowList => window::window_list_response(id, state),
        Request::Ping => Response::Ok { request_id: id },
    }
}

fn register_shortcut(
    id: MessageId,
    owner: &str,
    binding: &common::ShortcutBinding,
    state: &BabydraState,
) -> Response {
    match state.config.register_binding(owner, binding) {
        Ok(()) => Response::Ok { request_id: id },
        Err(error) => Response::Error {
            request_id: id,
            error: ProtocolError::Failed(error.to_string()),
        },
    }
}

fn unregister_shortcut(
    id: MessageId,
    owner: &str,
    binding_id: &str,
    state: &BabydraState,
) -> Response {
    if state.config.unregister_binding(owner, binding_id) {
        Response::Ok { request_id: id }
    } else {
        Response::Error {
            request_id: id,
            error: ProtocolError::NotFound,
        }
    }
}

fn list_shortcuts(id: MessageId, state: &BabydraState) -> Response {
    Response::Shortcuts {
        request_id: id,
        entries: state.config.shortcut_bindings(),
    }
}

fn handle_system(
    id: MessageId,
    target: common::ShortcutTarget,
    state: &mut BabydraState,
) -> Response {
    match target {
        common::ShortcutTarget::Command(command) => state.launch_command(&command),
        common::ShortcutTarget::Action(action) => {
            execute_action(state, action, SERIAL_COUNTER.next_serial())
        }
    }
    Response::Ok { request_id: id }
}
