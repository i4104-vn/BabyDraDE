
pub(crate) use crate::modules::wayland::models::ClipboardState;

pub(crate) mod policy {

    use common::constants::{MIME_TEXT_PREFIX, PREFERRED_TEXT_MIMES};

    pub(crate) fn preferred_mime(mimes: &[String]) -> Option<String> {
        for wanted in PREFERRED_TEXT_MIMES {
            if let Some(mime) = mimes.iter().find(|mime| mime.as_str() == *wanted) {
                return Some(mime.clone());
            }
        }
        mimes
            .iter()
            .find(|mime| mime.starts_with(MIME_TEXT_PREFIX))
            .cloned()
            .or_else(|| mimes.first().cloned())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn prefers_known_text_types() {
            let mimes = vec!["STRING".into(), "text/plain".into()];
            assert_eq!(preferred_mime(&mimes).as_deref(), Some("text/plain"));
        }

        #[test]
        fn falls_back_to_any_type() {
            let mimes = vec!["image/png".into()];
            assert_eq!(preferred_mime(&mimes).as_deref(), Some("image/png"));
            assert_eq!(preferred_mime(&[]), None);
        }
    }
}
