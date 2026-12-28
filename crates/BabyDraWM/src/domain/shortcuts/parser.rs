use super::Mods;
use common::constants::keyboard::{
    KEY_A, KEY_APOSTROPHE, KEY_BACKSLASH, KEY_BACKSPACE, KEY_BRACKET_LEFT, KEY_BRACKET_RIGHT,
    KEY_COMMA, KEY_DELETE, KEY_DOWN, KEY_END, KEY_EQUAL, KEY_ESCAPE, KEY_F1, KEY_GRAVE, KEY_HOME,
    KEY_INSERT, KEY_LEFT, KEY_MINUS, KEY_NEXT, KEY_PAUSE, KEY_PERIOD, KEY_PRINT, KEY_PRIOR,
    KEY_RETURN, KEY_RIGHT, KEY_SEMICOLON, KEY_SLASH, KEY_SPACE, KEY_TAB, KEY_UP,
    KEY_XF86_AUDIO_LOWER_VOLUME, KEY_XF86_AUDIO_MUTE, KEY_XF86_AUDIO_NEXT, KEY_XF86_AUDIO_PLAY,
    KEY_XF86_AUDIO_PREVIOUS, KEY_XF86_AUDIO_RAISE_VOLUME,
};

pub(crate) fn parse_modifiers(spec: &str) -> Option<Mods> {
    let mut mods = Mods::default();
    for token in spec.split('-') {
        match token.to_ascii_uppercase().as_str() {
            "" => continue,
            "S" => mods.shift = true,
            "C" => mods.ctrl = true,
            "A" => mods.alt = true,
            "W" => mods.win = true,
            _ => return None,
        }
    }
    Some(mods)
}

pub(crate) fn parse_combo(combo: &str) -> Option<(String, String)> {
    let (modifiers, key) = combo.rsplit_once('-')?;
    if modifiers.is_empty() || key.is_empty() {
        return None;
    }
    Some((modifiers.to_string(), key.to_string()))
}

pub(crate) fn to_keysym(name: &str) -> Option<u32> {
    let up = name.to_ascii_uppercase();

    if up.len() == 1 {
        let c = up.chars().next()?;
        if c.is_ascii_alphabetic() {
            return Some(KEY_A + (c as u32 - 'A' as u32));
        }
        if c.is_ascii_digit() {
            return Some(c as u32);
        }
    }

    if let Some(num) = up.strip_prefix('F') {
        if let Ok(n) = num.parse::<u8>() {
            if (1..=12).contains(&n) {
                return Some(f_key(n));
            }
        }
    }

    Some(match up.as_str() {
        "TAB" => KEY_TAB,
        "SPACE" => KEY_SPACE,
        "ENTER" | "RETURN" => KEY_RETURN,
        "ESC" | "ESCAPE" => KEY_ESCAPE,
        "BACKSPACE" | "BKSP" => KEY_BACKSPACE,
        "DELETE" | "DEL" => KEY_DELETE,
        "INSERT" => KEY_INSERT,
        "HOME" => KEY_HOME,
        "END" => KEY_END,
        "PAGEUP" | "PRIOR" => KEY_PRIOR,
        "PAGEDOWN" | "NEXT" => KEY_NEXT,
        "UP" => KEY_UP,
        "DOWN" => KEY_DOWN,
        "LEFT" => KEY_LEFT,
        "RIGHT" => KEY_RIGHT,
        "MINUS" => KEY_MINUS,
        "EQUAL" => KEY_EQUAL,
        "COMMA" => KEY_COMMA,
        "DOT" | "PERIOD" => KEY_PERIOD,
        "SLASH" => KEY_SLASH,
        "SEMICOLON" => KEY_SEMICOLON,
        "APOSTROPHE" => KEY_APOSTROPHE,
        "GRAVE" | "BACKQUOTE" => KEY_GRAVE,
        "BACKSLASH" => KEY_BACKSLASH,
        "LEFTBRACKET" | "BRACKETLEFT" => KEY_BRACKET_LEFT,
        "RIGHTBRACKET" | "BRACKETRIGHT" => KEY_BRACKET_RIGHT,
        "PRINT" | "PRINTSCREEN" => KEY_PRINT,
        "PAUSE" => KEY_PAUSE,
        "MUTE" => KEY_XF86_AUDIO_MUTE,
        "VOLUMEUP" => KEY_XF86_AUDIO_RAISE_VOLUME,
        "VOLUMEDOWN" => KEY_XF86_AUDIO_LOWER_VOLUME,
        "PLAYPAUSE" => KEY_XF86_AUDIO_PLAY,
        "PREVIOUSSONG" => KEY_XF86_AUDIO_PREVIOUS,
        "NEXTSONG" => KEY_XF86_AUDIO_NEXT,
        _ => return None,
    })
}

fn f_key(n: u8) -> u32 {
    KEY_F1 + (u32::from(n) - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::constants::keyboard::{KEY_A, KEY_F12, KEY_S, KEY_TAB};

    #[test]
    fn splits_combos_into_modifiers_and_key() {
        assert_eq!(
            parse_combo("W-S-t"),
            Some(("W-S".to_string(), "t".to_string()))
        );
        assert_eq!(
            parse_combo("A-F4"),
            Some(("A".to_string(), "F4".to_string()))
        );
        assert_eq!(parse_combo("t"), None);
        assert_eq!(parse_combo("-t"), None);
        assert_eq!(parse_combo("W-"), None);
    }

    #[test]
    fn maps_letters_to_lowercase_keysyms() {
        assert_eq!(to_keysym("s"), Some(KEY_S));
        assert_eq!(to_keysym("A"), Some(KEY_A));
        assert_eq!(to_keysym("f12"), Some(KEY_F12));
        assert_eq!(to_keysym("Tab"), Some(KEY_TAB));
        assert_eq!(to_keysym("nope"), None);
    }
}
