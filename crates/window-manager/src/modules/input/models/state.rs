use smithay::backend::input::KeyState;
use smithay::input::keyboard::{keysyms, ModifiersState};

use common::KeyboardAction;

pub(crate) struct KeyContext<'a, C> {
    pub(crate) state: &'a mut C,
    pub(crate) key_state: KeyState,
    pub(crate) modifiers: &'a ModifiersState,
    pub(crate) sym: u32,
    pub(crate) action: &'a mut Option<KeyboardAction>,
    pub(crate) alt_tab_hold: &'a mut Option<i32>,
    pub(crate) switcher_active: bool,
}

<<<<<<< HEAD
=======
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ImeChordState {
    armed: bool,
    cancelled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChordKey {
    Control,
    Shift,
}

impl ChordKey {
    fn from_sym(sym: u32) -> Option<Self> {
        match sym {
            keysyms::KEY_Control_L | keysyms::KEY_Control_R => Some(Self::Control),
            keysyms::KEY_Shift_L | keysyms::KEY_Shift_R => Some(Self::Shift),
            _ => None,
        }
    }

    /// Whether the chord's other modifier is still down after this release.
    fn other_held(self, mods: &ModifiersState) -> bool {
        match self {
            Self::Control => mods.shift && !mods.ctrl,
            Self::Shift => mods.ctrl && !mods.shift,
        }
    }
}

impl ImeChordState {
    /// Feeds a key event into the chord state machine.
    ///
    /// Returns `true` exactly once, on the release that completes a clean chord.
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

>>>>>>> refs/remotes/origin/main
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct ButtonForwarding {
    consumed: bool,
}

impl ButtonForwarding {
    pub(crate) fn unhandled() -> Self {
        Self::default()
    }

    #[cfg(test)]
    pub(crate) fn consumed() -> Self {
        Self { consumed: true }
    }

    pub(crate) fn consume(&mut self) {
        self.consumed = true;
    }

    pub(crate) fn should_forward(&self) -> bool {
        !self.consumed
    }
}

pub(crate) struct ButtonContext<'a, C> {
    pub(crate) state: &'a mut C,
    pub(crate) serial: smithay::utils::Serial,
    pub(crate) button_code: u32,
    pub(crate) time: u32,
    forwarding: ButtonForwarding,
}

impl<'a, C> ButtonContext<'a, C> {
    pub(crate) fn new(
        state: &'a mut C,
        serial: smithay::utils::Serial,
        button_code: u32,
        time: u32,
    ) -> Self {
        Self {
            state,
            serial,
            button_code,
            time,
            forwarding: ButtonForwarding::unhandled(),
        }
    }

    pub(crate) fn consume(&mut self) {
        self.forwarding.consume();
    }

    pub(crate) fn should_forward(&self) -> bool {
        self.forwarding.should_forward()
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
        assert!(
            !chord.update(
                KeyState::Pressed,
                keysyms::KEY_Control_L,
                &mods(true, false)
            ),
            "Ctrl press alone must not switch"
        );
        assert!(
            !chord.update(KeyState::Pressed, keysyms::KEY_Shift_L, &mods(true, true)),
            "Shift press completing the chord must not switch"
        );
        assert!(
            chord.update(KeyState::Released, keysyms::KEY_Shift_L, &mods(true, false)),
            "releasing Shift while Ctrl is held must switch"
        );
        assert!(
            !chord.update(
                KeyState::Released,
                keysyms::KEY_Control_L,
                &mods(false, false)
            ),
            "switch happens only once per chord"
        );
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
        assert!(
            !chord.update(KeyState::Pressed, 'a' as u32, &mods(true, true)),
            "the third key itself never switches"
        );
        assert!(
            !chord.update(KeyState::Released, keysyms::KEY_Shift_L, &mods(true, false)),
            "a Ctrl+Shift+key binding cancels the pending switch"
        );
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

    #[test]
    fn unhandled_events_are_forwarded() {
        let decision = ButtonForwarding::unhandled();
        assert!(decision.should_forward());
    }

    #[test]
    fn consumed_events_are_not_forwarded() {
        let decision = ButtonForwarding::consumed();
        assert!(!decision.should_forward());
    }

    #[test]
    fn consuming_an_event_is_idempotent() {
        let mut decision = ButtonForwarding::unhandled();
        decision.consume();
        assert!(!decision.should_forward());
        decision.consume();
        assert!(!decision.should_forward());
    }

    #[test]
    fn button_context_starts_unconsumed_and_can_be_consumed() {
        let mut state = ();
        let mut ctx = ButtonContext::new(&mut state, smithay::utils::Serial::from(7), 0x110, 42);
        assert_eq!(ctx.button_code, 0x110);
        assert!(ctx.should_forward());
        ctx.consume();
        assert!(!ctx.should_forward());
    }
}
