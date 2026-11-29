
use smithay::backend::input::KeyState;
use smithay::input::keyboard::ModifiersState;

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
