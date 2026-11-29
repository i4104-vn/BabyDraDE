
use serde::{Deserialize, Serialize};

use crate::core::shortcuts::parser::{parse_modifiers, to_keysym};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Shortcut {
    pub(crate) id: usize,
    pub(crate) modifiers: String,
    pub(crate) key: String,
    pub(crate) command: String,
    #[serde(default = "common::default_true")]
    pub(crate) enabled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Mods {
    pub(crate) shift: bool,
    pub(crate) ctrl: bool,
    pub(crate) alt: bool,
    pub(crate) win: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct ResolvedShortcut {
    pub(crate) mods: Mods,
    pub(crate) keysym: u32,
    pub(crate) command: String,
}

impl ResolvedShortcut {
    pub(crate) fn resolve(shortcut: &Shortcut) -> Option<Self> {
        if !shortcut.enabled {
            return None;
        }
        Some(Self {
            mods: parse_modifiers(&shortcut.modifiers)?,
            keysym: to_keysym(&shortcut.key)?,
            command: shortcut.command.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::types::keysyms;

    #[test]
    fn resolves_modifiers_and_key() {
        let shortcut = Shortcut {
            id: 1,
            modifiers: "W-S".into(),
            key: "s".into(),
            command: "echo hi".into(),
            enabled: true,
        };
        let resolved = ResolvedShortcut::resolve(&shortcut).unwrap();
        assert_eq!(resolved.keysym, keysyms::KEY_s);
        assert_eq!(
            resolved.mods,
            Mods {
                shift: true,
                win: true,
                ..Mods::default()
            }
        );
    }
}
