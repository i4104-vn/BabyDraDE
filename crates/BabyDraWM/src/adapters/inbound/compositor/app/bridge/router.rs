use super::ime;
use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::input::keyboard::shortcuts::execute_action;
use crate::adapters::inbound::compositor::modules::wayland::protocols::layer_shell;
use crate::adapters::inbound::compositor::modules::window::metadata;
use crate::adapters::inbound::compositor::ports::SystemActions;
use crate::adapters::inbound::ipc::{
    Message, MessageId, PointerState, ProtocolError, Request, Response, WindowTarget,
};
use smithay::{
    desktop::Window,
    input::pointer::CursorIcon,
    utils::{IsAlive, SERIAL_COUNTER},
};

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
        Request::WindowAction { action } => {
            BabydraState::handle_window_action(state, action);
            Response::Ok { request_id: id }
        }
        Request::CloseTargeted { target } => handle_close_targeted(id, target, state),
        Request::ActivateTargeted { target } => handle_activate_targeted(id, target, state),
        Request::CloseAllByApp { app_id } => handle_close_all_by_app(id, app_id, state),
        Request::ShortcutRegister { owner, binding } => {
            register_shortcut(id, owner, binding, state)
        }
        Request::ShortcutUnregister {
            owner,
            id: binding_id,
        } => unregister_shortcut(id, owner, binding_id, state),
        Request::ShortcutList => list_shortcuts(id, state),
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
        Request::ActiveWindow => {
            let info = state
                .active_window()
                .map(|window| state.active_window_info(Some(&window)));
            Response::ActiveWindow {
                request_id: id,
                info,
            }
        }
        Request::WindowList => Response::WindowList {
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
        },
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

fn handle_activate_targeted(
    id: MessageId,
    target: WindowTarget,
    state: &mut BabydraState,
) -> Response {
    use crate::adapters::inbound::compositor::modules::input::keyboard::focus;

    match find_target(state, target) {
        Some(window) => {
            state.unminimize_window(&window);
            focus::focus_window(state, window, SERIAL_COUNTER.next_serial());
            Response::Ok { request_id: id }
        }
        None => Response::Error {
            request_id: id,
            error: ProtocolError::NotFound,
        },
    }
}

fn handle_close_all_by_app(id: MessageId, app_id: String, state: &mut BabydraState) -> Response {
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

fn register_shortcut(
    id: MessageId,
    owner: String,
    binding: common::ShortcutBinding,
    state: &BabydraState,
) -> Response {
    match state.config.register_binding(&owner, binding) {
        Ok(()) => Response::Ok { request_id: id },
        Err(error) => Response::Error {
            request_id: id,
            error: ProtocolError::Failed(error.to_string()),
        },
    }
}

fn unregister_shortcut(
    id: MessageId,
    owner: String,
    binding_id: String,
    state: &BabydraState,
) -> Response {
    if state.config.unregister_binding(&owner, &binding_id) {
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
        common::ShortcutTarget::Command(command) => state.launch_command(command),
        common::ShortcutTarget::Action(action) => {
            execute_action(state, action, SERIAL_COUNTER.next_serial())
        }
    }
    Response::Ok { request_id: id }
}
