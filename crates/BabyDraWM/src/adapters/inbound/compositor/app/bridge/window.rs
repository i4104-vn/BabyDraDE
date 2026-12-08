use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::window::metadata;
use crate::adapters::inbound::ipc::{
    MessageId, ProtocolError, Response, WindowAction, WindowTarget,
};
use smithay::desktop::Window;

pub(super) fn handle_window(
    id: MessageId,
    action: WindowAction,
    state: &mut BabydraState,
) -> Response {
    BabydraState::handle_window_action(state, action);
    Response::Ok { request_id: id }
}

pub(super) fn handle_close_targeted(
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
