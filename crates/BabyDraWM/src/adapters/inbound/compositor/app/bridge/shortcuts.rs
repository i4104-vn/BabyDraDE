use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::ipc::{MessageId, ProtocolError, Response};

pub(super) fn register_shortcut(
    id: MessageId,
    owner: String,
    binding: common::ShortcutBinding,
    state: &BabydraState,
) -> Response {
    match state.config.registry().register(&owner, binding) {
        Ok(()) => Response::Ok { request_id: id },
        Err(error) => Response::Error {
            request_id: id,
            error: ProtocolError::Failed(error.to_string()),
        },
    }
}

pub(super) fn unregister_shortcut(
    id: MessageId,
    owner: String,
    binding_id: String,
    state: &BabydraState,
) -> Response {
    if state.config.registry().unregister(&owner, &binding_id) {
        Response::Ok { request_id: id }
    } else {
        Response::Error {
            request_id: id,
            error: ProtocolError::NotFound,
        }
    }
}

pub(super) fn list_shortcuts(id: MessageId, state: &BabydraState) -> Response {
    Response::Shortcuts {
        request_id: id,
        entries: state.config.registry().bindings(),
    }
}
