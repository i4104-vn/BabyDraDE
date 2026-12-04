use services::protocol::Event;

pub const SWITCH_METHOD: &str = "Switch Method";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImeSnapshot {
    language: String,
    method: String,
}

impl ImeSnapshot {
    pub fn from_event(event: &Event) -> Option<Self> {
        match event {
            Event::ImeStateChanged {
                language, method, ..
            } => Some(Self {
                language: language.clone(),
                method: method.clone(),
            }),
            _ => None,
        }
    }

    pub fn title(&self, previous: &Self) -> String {
        let name = if self.language != previous.language {
            language_name(&self.language)
        } else if self.method != previous.method {
            method_name(&self.method)
        } else {
            language_name(&self.language)
        };
        format!("{SWITCH_METHOD}: {name}")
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

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(language: &str, method: &str) -> ImeSnapshot {
        ImeSnapshot {
            language: language.to_string(),
            method: method.to_string(),
        }
    }

    fn event(language: &str, method: &str, charset: &str) -> Event {
        Event::ImeStateChanged {
            language: language.to_string(),
            method: method.to_string(),
            charset: charset.to_string(),
        }
    }

    #[test]
    fn parses_ime_state_event() {
        let parsed = ImeSnapshot::from_event(&event("vi", "telex", "unicode"));
        assert_eq!(parsed, Some(snapshot("vi", "telex")));
    }

    #[test]
    fn ignores_other_events() {
        assert_eq!(ImeSnapshot::from_event(&Event::CompositorReady), None);
    }

    #[test]
    fn language_switch_wins_over_method_change() {
        let previous = snapshot("vi", "telex");
        let next = snapshot("en", "");
        assert_eq!(next.title(&previous), "Switch Method: English");
    }

    #[test]
    fn method_switch_shows_method_name() {
        let previous = snapshot("vi", "telex");
        let next = snapshot("vi", "vni");
        assert_eq!(next.title(&previous), "Switch Method: VNI");
    }

    #[test]
    fn charset_only_change_keeps_snapshot_equal() {
        let previous = ImeSnapshot::from_event(&event("vi", "telex", "unicode"));
        let next = ImeSnapshot::from_event(&event("vi", "telex", "tcvn3"));
        assert_eq!(previous, next);
    }

    #[test]
    fn unknown_method_falls_back_to_its_id() {
        let previous = snapshot("vi", "telex");
        let next = snapshot("vi", "custom");
        assert_eq!(next.title(&previous), "Switch Method: custom");
    }
}
