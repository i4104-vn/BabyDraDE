
pub const MIME_UTF8_STRING: &str = "UTF8_STRING";
pub const MIME_STRING: &str = "STRING";
pub const MIME_TEXT_PLAIN_UTF8: &str = "text/plain;charset=utf-8";
pub const MIME_TEXT_PLAIN: &str = "text/plain";
pub const MIME_TEXT_PLAIN_UTF16LE: &str = "text/plain;charset=utf16le";
pub const MIME_TEXT_PREFIX: &str = "text/";

pub const PREFERRED_TEXT_MIMES: &[&str] = &[
    MIME_TEXT_PLAIN_UTF8,
    MIME_UTF8_STRING,
    MIME_TEXT_PLAIN,
    MIME_TEXT_PLAIN_UTF16LE,
    MIME_STRING,
];

pub const TEXT_MIME_ALIASES: &[&str] = &[
    MIME_UTF8_STRING,
    MIME_STRING,
    MIME_TEXT_PLAIN,
    MIME_TEXT_PLAIN_UTF8,
];

pub fn is_text_mime(mime: &str) -> bool {
    mime.starts_with(MIME_TEXT_PREFIX) || matches!(mime, MIME_UTF8_STRING | MIME_STRING)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_text_names_and_aliases() {
        for mime in ["text/plain", "text/html", MIME_UTF8_STRING, MIME_STRING] {
            assert!(is_text_mime(mime), "{mime} should be text");
        }
        for mime in ["image/png", "application/json", ""] {
            assert!(!is_text_mime(mime), "{mime} should not be text");
        }
    }
}
