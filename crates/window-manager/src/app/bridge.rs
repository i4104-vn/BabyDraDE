use std::time::Duration;

use crate::protocol::{
    Event, Message, MessageId, ProtocolError, Request, Response, WindowAction, WindowTarget,
    IME_TOPIC,
};
use ime::{Charset, EngineId, MethodId};
<<<<<<< HEAD
use smithay::{desktop::Window, utils::SERIAL_COUNTER};
=======
use smithay::{desktop::Window, input::pointer::CursorIcon, utils::SERIAL_COUNTER};
>>>>>>> refs/remotes/origin/main

use crate::{
    app::state::BabydraState,
    modules::{input::keyboard::shortcuts::execute_action, window::metadata},
    shared::ports::SystemActions,
};

fn handle(id: MessageId, request: Request, state: &mut BabydraState) -> Response {
    match request {
        Request::PointerControl {
            state: pointer_state,
            position,
        } => {
            apply_pointer_state(state, pointer_state, position);
            Response::Ok { request_id: id }
        }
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
        Request::ImeSetLanguage { language } => handle_ime_set_language(id, language, state),
        Request::ImeSetMethod { method } => handle_ime_set_method(id, method, state),
        Request::ImeSetCharset { charset } => handle_ime_set_charset(id, charset, state),
        Request::Ping => Response::Ok { request_id: id },
    }
}

<<<<<<< HEAD
=======
fn apply_pointer_state(
    state: &mut BabydraState,
    pointer_state: crate::protocol::PointerState,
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
        crate::protocol::PointerState::HiddenLocked => {
            state.input.pointer_input_locked = true;
            state.input.cursor_visible = false;
            state.input.forced_cursor = None;
        }
        crate::protocol::PointerState::Loading => {
            state.input.pointer_input_locked = false;
            state.input.cursor_visible = true;
            state.input.forced_cursor = Some(CursorIcon::Wait);
        }
        crate::protocol::PointerState::Normal => {
            state.input.pointer_input_locked = false;
            state.input.cursor_visible = true;
            state.input.forced_cursor = None;
            state.input.cursor_icon = CursorIcon::Default;
        }
    }
}

>>>>>>> refs/remotes/origin/main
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

fn handle_ime_set_language(id: MessageId, language: String, state: &mut BabydraState) -> Response {
    let engine = match language.as_str() {
        "en" => EngineId::EN,
        "vi" => EngineId::VI,
        _ => {
            return Response::Error {
                request_id: id,
                error: ProtocolError::Failed(format!("unsupported input language: {language}")),
            };
        }
    };
    if let Err(error) = state.ime.activate(engine) {
        return Response::Error {
            request_id: id,
            error: ProtocolError::Failed(error.to_string()),
        };
    }
    state.ime.reset_active();
    state.wayland.seat.text_input.clear_preedit();
    publish_ime_state(state);
    tracing::info!("IME language set to {language}");
    Response::Ok { request_id: id }
}

fn handle_ime_set_method(id: MessageId, method: String, state: &mut BabydraState) -> Response {
    let method_id = match method.as_str() {
        "telex" => MethodId::TELEX,
        "vni" => MethodId::VNI,
        "viqr" => MethodId::VIQR,
        "microsoft" => MethodId::MICROSOFT,
        "telex2" => MethodId::TELEX_2,
        "telex_w" => MethodId::TELEX_W,
        "telex_vni" => MethodId::TELEX_VNI,
        "telex_vni_viqr" => MethodId::TELEX_VNI_VIQR,
        "vni_french" => MethodId::VNI_FRENCH,
        _ => {
            return Response::Error {
                request_id: id,
                error: ProtocolError::Failed(format!("unsupported typing method: {method}")),
            };
        }
    };
    if state.ime.active_id() != Some(EngineId::VI) {
        if let Err(error) = state.ime.activate(EngineId::VI) {
            return Response::Error {
                request_id: id,
                error: ProtocolError::Failed(error.to_string()),
            };
        }
        state.ime.reset_active();
    }
    if let Err(error) = state.ime.select_method(EngineId::VI, method_id) {
        return Response::Error {
            request_id: id,
            error: ProtocolError::Failed(error.to_string()),
        };
    }
    state.ime.reset_active();
    state.wayland.seat.text_input.clear_preedit();
    publish_ime_state(state);
    tracing::info!("IME method set to {method}");
    Response::Ok { request_id: id }
}

fn handle_ime_set_charset(id: MessageId, charset: String, state: &mut BabydraState) -> Response {
    let Ok(charset_id) = charset.parse::<Charset>() else {
        return Response::Error {
            request_id: id,
            error: ProtocolError::Failed(format!("unsupported output charset: {charset}")),
        };
    };
    if let Err(error) = state.ime.select_charset(charset_id) {
        return Response::Error {
            request_id: id,
            error: ProtocolError::Failed(error.to_string()),
        };
    }
    state.ime.reset_active();
    state.wayland.seat.text_input.clear_preedit();
    publish_ime_state(state);
    tracing::info!("IME charset set to {charset}");
    Response::Ok { request_id: id }
}

pub(crate) fn publish_ime_state(state: &mut BabydraState) {
    let language = state
        .ime
        .active_id()
        .map(|id| id.to_string())
        .unwrap_or_default();
    let method = state
        .ime
        .active()
        .and_then(|engine| engine.active_method())
        .map(|id| id.to_string())
        .unwrap_or_default();
    let charset = state
        .ime
        .active_charset()
        .map(|charset| charset.as_str().to_string())
        .unwrap_or_default();
    let event = Event::ImeStateChanged {
        language,
        method,
        charset,
    };
    let _ = state
        .bus
        .publish_retained(IME_TOPIC, &event, Duration::from_secs(60));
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
