use crate::adapters::inbound::compositor::app::{bridge, models::runtime::BabydraState};
use ime::{EngineId, EngineUpdate};

fn should_intercept_ime(update: &EngineUpdate, applied: bool) -> bool {
    !update.forward && applied
}

pub(super) fn sync_ime_bypass(state: &mut BabydraState) {
    let bypass = state.wayland.seat.text_input.has_sensitive();
    if state.ime.is_bypassed() == bypass {
        return;
    }
    state.ime.set_bypass(bypass);
    state.wayland.seat.text_input.clear_preedit();
    tracing::debug!(bypass, "IME passthrough updated for text input content");
}

pub(super) fn apply_ime_update(state: &mut BabydraState, update: &EngineUpdate) -> bool {
    let applied = (update.preedit.is_some() || update.commit.is_some() || update.delete_before > 0)
        && state.wayland.seat.text_input.apply(
            update.preedit.as_deref(),
            update.delete_before,
            update.commit.as_deref(),
        );
    should_intercept_ime(update, applied)
}

pub(super) fn toggle_ime_language(state: &mut BabydraState) {
    let next = if state.ime.active_id() == Some(EngineId::VI) {
        EngineId::EN
    } else {
        EngineId::VI
    };
    if state.ime.activate(next).is_ok() {
        state.ime.reset_active();
        state.wayland.seat.text_input.clear_preedit();
    }
    tracing::info!("input language switched to {next}");
    bridge::publish_ime_state(state);
}
