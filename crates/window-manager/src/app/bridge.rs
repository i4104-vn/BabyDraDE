
use crate::protocol::{
    Message, MessageId, ProtocolError, Request, Response, WindowAction, WindowTarget,
};
use smithay::{desktop::Window, utils::SERIAL_COUNTER};

use crate::{
    app::state::BabydraState,
    modules::{input::keyboard::shortcuts::execute_action, window::metadata},
    shared::ports::SystemActions,
};

fn handle(id: MessageId, request: Request, state: &mut BabydraState) -> Response {
    match request {
        Request::WindowAction { action } => handle_window(id, action, state),
        Request::CloseTargeted { target } => handle_close_targeted(id, target, state),
        Request::ShortcutRegister { owner, binding } => register_shortcut(id, owner, binding),
        Request::ShortcutUnregister {
            owner,
            id: binding_id,
        } => unregister_shortcut(id, owner, binding_id),
        Request::ShortcutList => list_shortcuts(id),
        Request::RunCommand { command } => handle_command(id, command, state),
        Request::SystemAction { target } => handle_system(id, target, state),
        Request::Ping => Response::Ok { request_id: id },
    }
}

fn handle_window(id: MessageId, action: WindowAction, state: &mut BabydraState) -> Response {
    BabydraState::handle_window_action(state, action);
    Response::Ok { request_id: id }
}

fn handle_close_targeted(
    id: MessageId,
    target: WindowTarget,
    state: &mut BabydraState,
) -> Response {
    match find_target(state, target) {
        Some(window) => {
            state.close_window(&window);
            Response::Ok { request_id: id }
        }
        None => Response::Error {
            request_id: id,
            error: ProtocolError::NotFound,
        },
    }
}

fn find_target(state: &BabydraState, target: WindowTarget) -> Option<Window> {
    match target {
        WindowTarget::Focused => state.active_window(),
        WindowTarget::AppId(app_id) => state
            .windows
            .iter()
            .find(|window| metadata::get(window).is_some_and(|info| info.app_id == app_id))
            .cloned(),
        WindowTarget::Title(title) => state
            .windows
            .iter()
            .find(|window| metadata::get(window).is_some_and(|info| info.title.contains(&title)))
            .cloned(),
    }
}

fn register_shortcut(id: MessageId, owner: String, binding: common::ShortcutBinding) -> Response {
    match crate::shortcuts::register(&owner, binding) {
        Ok(()) => Response::Ok { request_id: id },
        Err(error) => Response::Error {
            request_id: id,
            error: ProtocolError::Failed(error.to_string()),
        },
    }
}

fn unregister_shortcut(id: MessageId, owner: String, binding_id: String) -> Response {
    match crate::shortcuts::unregister(&owner, &binding_id) {
        Ok(true) => Response::Ok { request_id: id },
        Ok(false) => Response::Error {
            request_id: id,
            error: ProtocolError::NotFound,
        },
        Err(error) => Response::Error {
            request_id: id,
            error: ProtocolError::Failed(error.to_string()),
        },
    }
}

fn list_shortcuts(id: MessageId) -> Response {
    match crate::shortcuts::bindings() {
        Ok(entries) => Response::Shortcuts {
            request_id: id,
            entries,
        },
        Err(error) => Response::Error {
            request_id: id,
            error: ProtocolError::Failed(error.to_string()),
        },
    }
}

fn handle_command(id: MessageId, command: String, state: &mut BabydraState) -> Response {
    state.launch_command(command);
    Response::Ok { request_id: id }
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
