pub(crate) use super::overlay_filter::{handle_launcher, handle_switcher};
pub(crate) use crate::adapters::inbound::compositor::modules::input::models::KeyContext;
use crate::adapters::inbound::compositor::modules::input::{
    keyboard::shortcuts::check_key_shortcut,
    keymap::{command_for, spawn_command, to_mods},
    InputContext,
};
use common::ShortcutTarget;
use ime::KeyEvent;
use smithay::{
    backend::input::KeyState,
    input::keyboard::{keysyms, KeysymHandle},
};

fn ime_key_sym_from(modified: u32, raw_latin: Option<u32>) -> u32 {
    if char::from_u32(modified).is_some_and(|ch| ch.is_ascii()) {
        return modified;
    }
    raw_latin.unwrap_or(modified)
}

fn ime_key_sym(handle: &KeysymHandle<'_>) -> u32 {
    ime_key_sym_from(
        handle.modified_sym().into(),
        handle.raw_latin_sym_or_raw_current_sym().map(u32::from),
    )
}

fn is_modifier_key(sym: u32) -> bool {
    matches!(
        sym,
        keysyms::KEY_Shift_L
            | keysyms::KEY_Shift_R
            | keysyms::KEY_Caps_Lock
            | keysyms::KEY_Shift_Lock
            | keysyms::KEY_Control_L
            | keysyms::KEY_Control_R
            | keysyms::KEY_Alt_L
            | keysyms::KEY_Alt_R
            | keysyms::KEY_Super_L
            | keysyms::KEY_Super_R
            | keysyms::KEY_ISO_Level3_Shift
    )
}

pub(crate) fn handle_ime_chord<C: InputContext>(ctx: &mut KeyContext<'_, C>) {
    let modifiers = *ctx.modifiers;
    let switched = ctx
        .state
        .ime_chord_mut()
        .update(ctx.key_state, ctx.sym, &modifiers);
    if switched {
        ctx.state.toggle_ime_language();
    }
}

pub(crate) fn handle_ime<C: InputContext>(
    ctx: &mut KeyContext<'_, C>,
    handle: &KeysymHandle<'_>,
) -> bool {
    if ctx.key_state != KeyState::Pressed {
        return false;
    }

    if matches!(ctx.sym, keysyms::KEY_Control_L | keysyms::KEY_Control_R) {
        if ctx.state.has_active_text_input() {
            ctx.state.sync_ime_bypass();
            let update = ctx.state.ime_mut().process(KeyEvent::pressed(ctx.sym));
            ctx.state.apply_ime_update(&update);
        }
        return false;
    }

    if is_modifier_key(ctx.sym) {
        return false;
    }

    if ctx.modifiers.ctrl
        || ctx.modifiers.alt
        || ctx.modifiers.logo
        || ctx.modifiers.iso_level3_shift
    {
        return false;
    }
    ctx.state.sync_ime_bypass();
    if !ctx.state.has_active_text_input() {
        return false;
    }

    let update = ctx
        .state
        .ime_mut()
        .process(KeyEvent::pressed(ime_key_sym(handle)));
    ctx.state.apply_ime_update(&update)
}

pub(crate) fn handle_shortcuts<C: InputContext>(
    ctx: &mut KeyContext<'_, C>,
    handle: &KeysymHandle<'_>,
) -> bool {
    if ctx.key_state != KeyState::Pressed {
        return false;
    }

    if let Some(action) = check_key_shortcut(ctx.modifiers, ctx.sym) {
        *ctx.action = Some(action);
        return true;
    }

    let Some(raw) = handle.raw_latin_sym_or_raw_current_sym() else {
        return false;
    };
    let raw_sym: u32 = raw.into();

    match ctx
        .state
        .registered_shortcut(to_mods(ctx.modifiers), raw_sym)
    {
        Some(ShortcutTarget::Action(action)) => {
            *ctx.action = Some(action);
            return true;
        }
        Some(ShortcutTarget::Command(command)) => {
            spawn_command(&*ctx.state, &command);
            return true;
        }
        None => {}
    }

    if let Some(command) = command_for(&*ctx.state, ctx.modifiers, raw_sym) {
        spawn_command(&*ctx.state, &command);
        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_modifier_keysyms_are_skipped_by_the_ime() {
        for sym in [
            keysyms::KEY_Shift_L,
            keysyms::KEY_Shift_R,
            keysyms::KEY_Control_L,
            keysyms::KEY_Control_R,
            keysyms::KEY_Caps_Lock,
        ] {
            assert!(is_modifier_key(sym), "keysym {sym:#x} is a modifier");
        }
        for sym in [u32::from('a'), keysyms::KEY_BackSpace, keysyms::KEY_space] {
            assert!(!is_modifier_key(sym), "keysym {sym:#x} is not a modifier");
        }
    }
}
