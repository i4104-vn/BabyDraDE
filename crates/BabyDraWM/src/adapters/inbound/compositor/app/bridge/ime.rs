use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::ipc::{Event, MessageId, ProtocolError, Response, IME_TOPIC};
use ime::{Charset, EngineId, MethodId};
use std::time::Duration;

pub(super) fn handle_ime_set_language(
    id: MessageId,
    language: String,
    state: &mut BabydraState,
) -> Response {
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

pub(super) fn handle_ime_set_method(
    id: MessageId,
    method: String,
    state: &mut BabydraState,
) -> Response {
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

pub(super) fn handle_ime_set_charset(
    id: MessageId,
    charset: String,
    state: &mut BabydraState,
) -> Response {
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
