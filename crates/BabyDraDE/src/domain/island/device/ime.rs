#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImeSnapshot {
    language: String,
    method: String,
}

impl ImeSnapshot {
    pub fn new(language: impl Into<String>, method: impl Into<String>) -> Self {
        Self {
            language: language.into(),
            method: method.into(),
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
        name.to_string()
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
        ImeSnapshot::new(language, method)
    }

    #[test]
    fn language_switch_wins_over_method_change() {
        let previous = snapshot("vi", "telex");
        let next = snapshot("en", "");

        assert_eq!(next.title(&previous), "English");
    }

    #[test]
    fn method_switch_shows_method_name() {
        let previous = snapshot("vi", "telex");
        let next = snapshot("vi", "vni");

        assert_eq!(next.title(&previous), "VNI");
    }

    #[test]
    fn unknown_method_falls_back_to_its_id() {
        let previous = snapshot("vi", "telex");
        let next = snapshot("vi", "custom");

        assert_eq!(next.title(&previous), "custom");
    }
}
