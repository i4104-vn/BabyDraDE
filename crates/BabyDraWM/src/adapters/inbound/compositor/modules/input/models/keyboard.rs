use common::enums::ChordKey;
use common::KeyboardAction;
use smithay::backend::input::KeyState;
use smithay::input::keyboard::{keysyms, ModifiersState};

pub(crate) struct KeyContext<'a, C> {
    pub(crate) state: &'a mut C,
    pub(crate) key_state: KeyState,
    pub(crate) modifiers: &'a ModifiersState,
    pub(crate) sym: u32,
    pub(crate) action: &'a mut Option<KeyboardAction>,
    pub(crate) alt_tab_hold: &'a mut Option<i32>,
    pub(crate) switcher_active: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ImeChordState {
    armed: bool,
    cancelled: bool,
}

trait ChordKeyExt: Sized {
    fn from_sym(sym: u32) -> Option<Self>;
    fn other_held(self, mods: &ModifiersState) -> bool;
}

impl ChordKeyExt for ChordKey {
    fn from_sym(sym: u32) -> Option<Self> {
        match sym {
            keysyms::KEY_Control_L | keysyms::KEY_Control_R => Some(Self::Control),
            keysyms::KEY_Shift_L | keysyms::KEY_Shift_R => Some(Self::Shift),
            _ => None,
        }
    }

    fn other_held(self, mods: &ModifiersState) -> bool {
        match self {
            Self::Control => mods.shift && !mods.ctrl,
            Self::Shift => mods.ctrl && !mods.shift,
        }
    }
}

impl ImeChordState {
    pub(crate) fn update(&mut self, state: KeyState, sym: u32, mods: &ModifiersState) -> bool {
        let both_held = mods.ctrl && mods.shift;
        match (state, ChordKey::from_sym(sym)) {
            (KeyState::Pressed, Some(_)) => {
                if both_held {
                    if !self.armed {
                        self.armed = true;
                        self.cancelled = false;
                    }
                } else {
                    *self = Self::default();
                }
                false
            }
            (KeyState::Pressed, None) => {
                if both_held {
                    self.cancelled = true;
                }
                false
            }
            (KeyState::Released, Some(key)) => {
                let switched = self.armed && !self.cancelled && key.other_held(mods);
                *self = Self::default();
                switched
            }
            (KeyState::Released, None) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mods(ctrl: bool, shift: bool) -> ModifiersState {
        ModifiersState {
            ctrl,
            shift,
            ..ModifiersState::default()
        }
    }

    #[test]
    fn chord_switches_on_release_not_on_press() {
        let mut chord = ImeChordState::default();
        assert!(!chord.update(
            KeyState::Pressed,
            keysyms::KEY_Control_L,
            &mods(true, false)
        ));
        assert!(!chord.update(KeyState::Pressed, keysyms::KEY_Shift_L, &mods(true, true)));
        assert!(chord.update(KeyState::Released, keysyms::KEY_Shift_L, &mods(true, false)));
        assert!(!chord.update(
            KeyState::Released,
            keysyms::KEY_Control_L,
            &mods(false, false)
        ));
    }

    #[test]
    fn control_release_first_also_switches() {
        let mut chord = ImeChordState::default();
        chord.update(KeyState::Pressed, keysyms::KEY_Shift_L, &mods(false, true));
        chord.update(KeyState::Pressed, keysyms::KEY_Control_L, &mods(true, true));
        assert!(chord.update(
            KeyState::Released,
            keysyms::KEY_Control_L,
            &mods(false, true)
        ));
    }

    #[test]
    fn third_key_cancels_the_pending_switch() {
        let mut chord = ImeChordState::default();
        chord.update(
            KeyState::Pressed,
            keysyms::KEY_Control_L,
            &mods(true, false),
        );
        chord.update(KeyState::Pressed, keysyms::KEY_Shift_L, &mods(true, true));
        assert!(!chord.update(KeyState::Pressed, 'a' as u32, &mods(true, true)));
        assert!(!chord.update(KeyState::Released, keysyms::KEY_Shift_L, &mods(true, false)));
    }

    #[test]
    fn a_new_chord_can_switch_after_a_cancelled_one() {
        let mut chord = ImeChordState::default();
        chord.update(
            KeyState::Pressed,
            keysyms::KEY_Control_L,
            &mods(true, false),
        );
        chord.update(KeyState::Pressed, keysyms::KEY_Shift_L, &mods(true, true));
        chord.update(KeyState::Pressed, 'a' as u32, &mods(true, true));
        chord.update(KeyState::Released, keysyms::KEY_Shift_L, &mods(true, false));
        chord.update(
            KeyState::Released,
            keysyms::KEY_Control_L,
            &mods(false, false),
        );
        chord.update(
            KeyState::Pressed,
            keysyms::KEY_Control_L,
            &mods(true, false),
        );
        chord.update(KeyState::Pressed, keysyms::KEY_Shift_L, &mods(true, true));
        assert!(chord.update(KeyState::Released, keysyms::KEY_Shift_L, &mods(true, false)));
    }

    #[test]
    fn shift_alone_never_switches() {
        let mut chord = ImeChordState::default();
        assert!(!chord.update(KeyState::Pressed, keysyms::KEY_Shift_L, &mods(false, true)));
        assert!(!chord.update(
            KeyState::Released,
            keysyms::KEY_Shift_L,
            &mods(false, false)
        ));
    }
}
