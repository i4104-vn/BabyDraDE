use super::state::TopbarOverlay;
use ::ime::InputEngine;
use std::time::{Duration, Instant};

const NOTICE_DURATION: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ImeSnapshot {
    language: String,
    method: String,
}

impl ImeSnapshot {
    fn from_registry(registry: &ime::EngineRegistry) -> Option<Self> {
        let language = registry.active_id()?.to_string();
        let method = registry
            .active()
            .and_then(|engine| engine.active_method())
            .map_or_else(String::new, |method| method.to_string());
        Some(Self { language, method })
    }

    fn title(&self, previous: &Self) -> String {
        if self.language != previous.language {
            language_name(&self.language).to_string()
        } else if self.method != previous.method {
            method_name(&self.method).to_string()
        } else {
            language_name(&self.language).to_string()
        }
    }
}

fn language_name(language: &str) -> &str {
    match language {
        "vi" => "Vietnamese",
        "en" => "English",
        other => other,
    }
}

fn method_name(method: &str) -> &str {
    match method {
        "telex" => "Telex",
        "vni" => "VNI",
        "viqr" => "VIQR",
        "microsoft" => "Microsoft layout",
        "telex2" => "Telex 2",
        "telex_w" => "Telex W",
        "telex_vni" => "Telex + VNI",
        "telex_vni_viqr" => "Telex + VNI + VIQR",
        "vni_french" => "VNI Bàn phím tiếng Pháp",
        "" => "Default",
        other => other,
    }
}

pub(super) fn sync(overlay: &mut TopbarOverlay, registry: &ime::EngineRegistry) {
    let Some(snapshot) = ImeSnapshot::from_registry(registry) else {
        return;
    };
    if let Some(previous) = overlay.ime_state.as_ref() {
        if previous != &snapshot {
            overlay.ime_notice = Some((snapshot.title(previous), Instant::now()));
            overlay.notify_ime_change();
        }
    }
    overlay.ime_state = Some(snapshot);
}

pub(super) fn poll(overlay: &mut TopbarOverlay) {
    let now = Instant::now();

    if overlay
        .ime_notice
        .as_ref()
        .is_some_and(|(_, shown_at)| shown_at.elapsed() >= NOTICE_DURATION)
    {
        overlay.clear_ime_notice();
    }
}
