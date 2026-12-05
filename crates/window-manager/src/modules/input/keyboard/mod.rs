use smithay::{
    backend::input::{Event, InputBackend, KeyboardKeyEvent},
    input::keyboard::FilterResult,
    utils::SERIAL_COUNTER,
};

use crate::modules::input::InputContext;

use self::shortcuts::execute_action;
use filters::KeyContext;

pub(crate) use focus::cycle_window_focus;

pub(crate) fn handle_keyboard<B: InputBackend, K: KeyboardKeyEvent<B>>(
    state: &mut impl InputContext,
    event: K,
) {
    let serial = SERIAL_COUNTER.next_serial();
    let time = Event::time_msec(&event);

    let mut action_to_execute = None;
    let mut alt_tab_hold: Option<i32> = None;

    state.keyboard_input(
        event.key_code(),
        event.state(),
        serial,
        time,
        |state, modifiers, handle| {
            let switcher_active = state.switcher_is_active();
            let mut ctx = KeyContext {
                state,
                key_state: event.state(),
                modifiers,
                sym: handle.modified_sym().into(),
                action: &mut action_to_execute,
                alt_tab_hold: &mut alt_tab_hold,
                switcher_active,
            };

            filters::handle_ime_chord(&mut ctx);

            if filters::handle_launcher(&mut ctx, &handle) {
                return FilterResult::Intercept(());
            }
            if filters::handle_switcher(&mut ctx) {
                return FilterResult::Intercept(());
            }
            if filters::handle_shortcuts(&mut ctx, &handle) {
                return FilterResult::Intercept(());
            }
            if filters::handle_ime(&mut ctx, &handle) {
                return FilterResult::Intercept(());
            }
            FilterResult::Forward
        },
    );

    if let Some(action) = action_to_execute {
        execute_action(state, action, serial);
    }
    if let Some(direction) = alt_tab_hold {
        if state.switcher_is_active() {
            state.switcher_tab_pressed(direction);
        }
    }
}

pub(crate) mod filters;

pub(crate) mod focus;

pub(crate) mod shortcuts;
