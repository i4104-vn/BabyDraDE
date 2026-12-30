use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::input::keyboard::focus;
use crate::adapters::inbound::compositor::modules::window::metadata;
use crate::adapters::inbound::ipc::{
    MessageId, PointerState, ProtocolError, Response, WindowTarget,
};
use smithay::{
    desktop::Window,
    input::pointer::CursorIcon,
    utils::{IsAlive, SERIAL_COUNTER},
};

pub(super) fn apply_pointer_state(
    state: &mut BabydraState,
    pointer_state: PointerState,
    position: Option<(f64, f64)>,
) {
    if let Some((mut x, mut y)) = position {
        if let Some(output) = state.windows.space.outputs().next().cloned() {
            if let Some(geo) = state.windows.space.output_geometry(&output) {
                x = x.clamp(f64::from(geo.loc.x), f64::from(geo.loc.x + geo.size.w));
                y = y.clamp(f64::from(geo.loc.y), f64::from(geo.loc.y + geo.size.h));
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

pub(super) fn handle_activate_targeted(
    id: MessageId,
    target: WindowTarget,
    state: &mut BabydraState,
) -> Response {
    match find_target(state, target) {
        Some(window) => {
            state.unminimize_window(&window);
            focus::focus_window(state, &window, SERIAL_COUNTER.next_serial());
            Response::Ok { request_id: id }
        }
        None => Response::Error {
            request_id: id,
            error: ProtocolError::NotFound,
        },
    }
}

pub(super) fn handle_close_all_by_app(
    id: MessageId,
    app_id: String,
    state: &mut BabydraState,
) -> Response {
    let app_id = if app_id.is_empty() {
        state
            .active_window()
            .and_then(|window| metadata::get(&window))
            .map(|info| info.app_id)
            .unwrap_or_default()
    } else {
        app_id
    };
    let windows: Vec<Window> = state
        .windows
        .iter()
        .filter(|window| {
            metadata::get(window).is_some_and(|info| info.app_id == app_id && !app_id.is_empty())
        })
        .cloned()
        .collect();
    if windows.is_empty() {
        return Response::Error {
            request_id: id,
            error: ProtocolError::NotFound,
        };
    }
    for window in &windows {
        state.close_window(window);
    }
    Response::Ok { request_id: id }
}

pub(super) fn active_window_response(id: MessageId, state: &BabydraState) -> Response {
    let info = state
        .active_window()
        .map(|window| state.active_window_info(Some(&window)));
    Response::ActiveWindow {
        request_id: id,
        info,
    }
}

pub(super) fn window_list_response(id: MessageId, state: &BabydraState) -> Response {
    Response::WindowList {
        request_id: id,
        windows: state
            .windows
            .iter()
            .rev()
            .filter(|window| {
                window.alive()
                    && metadata::get(window).is_some_and(|info| !info.is_always_on_top_kind())
            })
            .map(|window| state.active_window_info(Some(window)))
            .collect(),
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
            .find(|window| metadata::get(window).is_some_and(|info| info.title == title))
            .cloned()
            .or_else(|| {
                state
                    .windows
                    .iter()
                    .find(|window| {
                        metadata::get(window).is_some_and(|info| info.title.contains(&title))
                    })
                    .cloned()
            }),
    }
}
