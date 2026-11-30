use crate::model::Charset;

/// Encodes Unicode Vietnamese text into the requested output charset.
pub(crate) fn encode(charset: Charset, text: &str) -> String {
    if charset == Charset::Unicode || text.is_empty() {
        return text.to_string();
    }
    bamboo_core::encode_charset(to_bamboo(charset), text).into_owned()
}

fn to_bamboo(charset: Charset) -> bamboo_core::Charset {
    match charset {
        Charset::Unicode => bamboo_core::Charset::Unicode,
        Charset::Tcvn3 => bamboo_core::Charset::Tcvn3,
        Charset::VniWindows => bamboo_core::Charset::VniWindows,
        Charset::UnicodeCompound => bamboo_core::Charset::UnicodeCompound,
        Charset::Windows1258 => bamboo_core::Charset::Windows1258,
        Charset::Viqr => bamboo_core::Charset::Viqr,
        Charset::Viscii => bamboo_core::Charset::Viscii,
        Charset::Vps => bamboo_core::Charset::Vps,
        Charset::Bkhcm1 => bamboo_core::Charset::Bkhcm1,
        Charset::Bkhcm2 => bamboo_core::Charset::Bkhcm2,
        Charset::VietwareX => bamboo_core::Charset::VietwareX,
        Charset::VietwareFull => bamboo_core::Charset::VietwareFull,
        Charset::Utf8 => bamboo_core::Charset::Utf8,
        Charset::NcrDecimal => bamboo_core::Charset::NcrDecimal,
        Charset::NcrHex => bamboo_core::Charset::NcrHex,
        Charset::UnicodeCStringHex => bamboo_core::Charset::UnicodeCStringHex,
        Charset::UnicodeCStringDecimal => bamboo_core::Charset::UnicodeCStringDecimal,
    }
}

#[cfg(test)]
mod tests {
    use super::encode;
    use crate::model::Charset;

    #[test]
    fn encodes_common_charsets() {
        assert_eq!(encode(Charset::Viqr, "tiếng Việt"), "tie^'ng Vie^.t");
        assert_eq!(encode(Charset::NcrDecimal, "á"), "&#225;");
        assert_eq!(encode(Charset::Unicode, "Việt"), "Việt");
    }
}
