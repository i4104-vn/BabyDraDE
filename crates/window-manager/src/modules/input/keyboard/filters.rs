use smithay::{
    backend::input::KeyState,
    input::keyboard::{keysyms, xkb, KeysymHandle},
};

use common::ShortcutTarget;
use ime::KeyEvent;

pub(crate) use crate::modules::input::models::KeyContext;
use crate::modules::input::{
    keyboard::shortcuts::{check_key_shortcut, KeyboardAction},
    keymap::{
        matcher::{command_for, to_mods},
        spawn_command,
    },
    InputContext,
};
use crate::shared::ports::{CaretSelection, CaretUnit};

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

<<<<<<< HEAD
=======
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

>>>>>>> refs/remotes/origin/main
pub(crate) fn handle_launcher<C: InputContext>(
    ctx: &mut KeyContext<'_, C>,
    handle: &KeysymHandle<'_>,
) -> bool {
    if !ctx.state.launcher_is_visible() {
        return false;
    }

    let search_active = ctx.state.launcher_search_is_active();
    let sym = ctx.sym;
    let modifiers = ctx.modifiers;

    let arrow = match sym {
        keysyms::KEY_Up => Some(-1),
        keysyms::KEY_Down => Some(1),
        _ => None,
    };
    if let Some(direction) = arrow {
        match ctx.key_state {
            KeyState::Pressed => {
                if search_active {
                    ctx.state.launcher_search_move(direction);
                } else if ctx.state.launcher_arrow_pressed(direction) {
                    ctx.state.launcher_move_selection(direction);
                }
            }
            KeyState::Released => {
                if !search_active {
                    ctx.state.launcher_arrow_released(direction);
                }
            }
        }
        return true;
    }

    if ctx.key_state != KeyState::Pressed {
        return false;
    }

    match sym {
        keysyms::KEY_Return | keysyms::KEY_KP_Enter => {
            ctx.state.launcher_activate();
            return true;
        }
        keysyms::KEY_Escape => {
            if !ctx.state.launcher_search_escape() {
                ctx.state.launcher_close();
            }
            return true;
        }
        keysyms::KEY_BackSpace => {
            let search = ctx.state.launcher_search_text_mut();
            if modifiers.ctrl {
                search.delete_word();
            } else {
                search.backspace();
            }
            return true;
        }
        keysyms::KEY_Delete | keysyms::KEY_KP_Delete if search_active => {
            ctx.state.launcher_search_text_mut().delete();
            return true;
        }
        keysyms::KEY_Home | keysyms::KEY_KP_Home if search_active => {
            ctx.state.launcher_search_text_mut().home(modifiers.shift);
            return true;
        }
        keysyms::KEY_End | keysyms::KEY_KP_End if search_active => {
            ctx.state.launcher_search_text_mut().end(modifiers.shift);
            return true;
        }
        keysyms::KEY_a | keysyms::KEY_A
            if search_active && modifiers.ctrl && !modifiers.logo && !modifiers.alt =>
        {
            ctx.state.launcher_search_text_mut().select_all();
            return true;
        }
        _ => {}
    }

    if search_active && !modifiers.logo && !modifiers.alt {
        let caret_move = match sym {
            keysyms::KEY_Left | keysyms::KEY_KP_Left => Some((-1, modifiers.ctrl)),
            keysyms::KEY_Right | keysyms::KEY_KP_Right => Some((1, modifiers.ctrl)),
            _ => None,
        };
        if let Some((direction, word)) = caret_move {
            let unit = if word {
                CaretUnit::Word
            } else {
                CaretUnit::Character
            };
            let selection = if modifiers.shift {
                CaretSelection::Extend
            } else {
                CaretSelection::Move
            };
            ctx.state
                .launcher_search_text_mut()
                .move_caret(direction, unit, selection);
            return true;
        }
    }

    if !modifiers.logo && !modifiers.ctrl && !modifiers.alt {
        let text = xkb::keysym_to_utf8(handle.modified_sym());
        if let Some(character) = text.chars().next() {
            if !character.is_control() {
                ctx.state
                    .launcher_search_text_mut()
                    .insert(&character.to_string());
                return true;
            }
        }
    }

    false
}

pub(crate) fn handle_switcher<C: InputContext>(ctx: &mut KeyContext<'_, C>) -> bool {
    let sym = ctx.sym;
    let modifiers = ctx.modifiers;
    let switcher_active = ctx.switcher_active;

    let is_alt_tab = modifiers.alt && (sym == keysyms::KEY_Tab || sym == keysyms::KEY_ISO_Left_Tab);
    if is_alt_tab {
        let backwards = modifiers.shift || sym == keysyms::KEY_ISO_Left_Tab;
        let direction = if backwards { -1 } else { 1 };
        match ctx.key_state {
            KeyState::Pressed => {
                if ctx.state.switcher_is_active() {
                    if ctx.state.switcher_tab_pressed(direction) {
                        ctx.state.cycle_alt_tab(backwards);
                    }
                } else if let Some(action) = check_key_shortcut(modifiers, sym) {
                    *ctx.action = Some(action);
                    *ctx.alt_tab_hold = Some(direction);
                }
            }
            KeyState::Released => {
                ctx.state.switcher_tab_released(direction);
            }
        }
        return true;
    }

    if switcher_active
        && ctx.key_state == KeyState::Released
        && (sym == keysyms::KEY_Tab || sym == keysyms::KEY_ISO_Left_Tab)
    {
        let backwards = modifiers.shift || sym == keysyms::KEY_ISO_Left_Tab;
        ctx.state
            .switcher_tab_released(if backwards { -1 } else { 1 });
        return true;
    }

    if switcher_active
        && ctx.key_state == KeyState::Pressed
        && sym == keysyms::KEY_Escape
        && !modifiers.logo
    {
        *ctx.action = Some(KeyboardAction::AltTabCancel);
        return true;
    }

    if switcher_active
        && ctx.key_state == KeyState::Released
        && matches!(
            sym,
            keysyms::KEY_Alt_L | keysyms::KEY_Alt_R | keysyms::KEY_Tab | keysyms::KEY_ISO_Left_Tab
        )
    {
        *ctx.action = Some(KeyboardAction::AltTabCommit);
    }

    false
}

<<<<<<< HEAD
=======
/// Tracks Ctrl+Shift before any other filter, so a third key is never swallowed
/// while a pending language switch is being tracked.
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

>>>>>>> refs/remotes/origin/main
pub(crate) fn handle_ime<C: InputContext>(
    ctx: &mut KeyContext<'_, C>,
    handle: &KeysymHandle<'_>,
) -> bool {
<<<<<<< HEAD
    if ctx.key_state == KeyState::Pressed
        && ctx.modifiers.ctrl
        && ctx.modifiers.shift
        && matches!(
            ctx.sym,
            keysyms::KEY_Shift_L
                | keysyms::KEY_Shift_R
                | keysyms::KEY_Control_L
                | keysyms::KEY_Control_R
        )
    {
        ctx.state.toggle_ime_language();
        return true;
    }

    if ctx.key_state != KeyState::Pressed {
        return false;
    }
=======
    if ctx.key_state != KeyState::Pressed {
        return false;
    }

    // Ctrl releases the pending syllable on press, but the key itself still has
    // to be forwarded so the client sees the modifier change.
    if matches!(ctx.sym, keysyms::KEY_Control_L | keysyms::KEY_Control_R) {
        if ctx.state.has_active_text_input() {
            ctx.state.sync_ime_bypass();
            let update = ctx.state.ime_mut().process(KeyEvent::pressed(ctx.sym));
            ctx.state.apply_ime_update(update);
        }
        return false;
    }

    // Shift (and the other modifiers) must not commit or compose anything.
    if is_modifier_key(ctx.sym) {
        return false;
    }

>>>>>>> refs/remotes/origin/main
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
    ctx.state.apply_ime_update(update)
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
            spawn_command(&*ctx.state, command);
            return true;
        }
        None => {}
    }

    if let Some(command) = command_for(&*ctx.state, ctx.modifiers, raw_sym) {
        spawn_command(&*ctx.state, command);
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
