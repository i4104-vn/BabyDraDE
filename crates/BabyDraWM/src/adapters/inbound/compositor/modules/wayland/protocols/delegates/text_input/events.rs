use smithay::reexports::wayland_protocols::wp::text_input::zv3::server::zwp_text_input_v3::{
    ContentHint, ContentPurpose,
};
use smithay::reexports::wayland_server::WEnum;

pub(super) fn preedit_cursor(text: &str) -> i32 {
    text.len() as i32
}

pub(super) fn preedit_argument(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}

pub(super) fn is_sensitive_content(
    hint: WEnum<ContentHint>,
    purpose: WEnum<ContentPurpose>,
) -> bool {
    let sensitive_hint = match hint {
        WEnum::Value(hint) => hint.contains(ContentHint::SensitiveData),
        WEnum::Unknown(_) => false,
    };
    sensitive_hint
        || matches!(
            purpose,
            WEnum::Value(ContentPurpose::Password | ContentPurpose::Pin)
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preedit_cursor_tracks_end_of_composed_text() {
        assert_eq!(preedit_cursor(""), 0);
        assert_eq!(preedit_cursor("h"), 1);
        assert_eq!(preedit_cursor("hoa"), 3);
        assert_eq!(preedit_cursor("hoà"), 4);
    }

    #[test]
    fn password_and_pin_purposes_are_sensitive() {
        assert!(is_sensitive_content(
            WEnum::Value(ContentHint::None),
            WEnum::Value(ContentPurpose::Password)
        ));
        assert!(is_sensitive_content(
            WEnum::Value(ContentHint::None),
            WEnum::Value(ContentPurpose::Pin)
        ));
    }

    #[test]
    fn sensitive_data_hint_is_sensitive_even_with_normal_purpose() {
        assert!(is_sensitive_content(
            WEnum::Value(ContentHint::SensitiveData),
            WEnum::Value(ContentPurpose::Normal)
        ));
    }

    #[test]
    fn normal_and_terminal_fields_still_allow_composition() {
        assert!(!is_sensitive_content(
            WEnum::Value(ContentHint::None),
            WEnum::Value(ContentPurpose::Normal)
        ));
        assert!(!is_sensitive_content(
            WEnum::Value(ContentHint::None),
            WEnum::Value(ContentPurpose::Terminal)
        ));
    }
}
