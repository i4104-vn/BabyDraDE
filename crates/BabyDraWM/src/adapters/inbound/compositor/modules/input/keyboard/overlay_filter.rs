use crate::adapters::inbound::compositor::modules::input::{
    keyboard::shortcuts::{check_key_shortcut, KeyboardAction},
    models::KeyContext,
    InputContext,
};
use crate::adapters::inbound::compositor::ports::{CaretSelection, CaretUnit};
use smithay::{
    backend::input::KeyState,
    input::keyboard::{keysyms, xkb, KeysymHandle},
};

fn selection_mode(modifiers: &smithay::input::keyboard::ModifiersState) -> CaretSelection {
    if modifiers.shift {
        CaretSelection::Extend
    } else {
        CaretSelection::Move
    }
}

fn handle_launcher_arrow<C: InputContext>(
    ctx: &mut KeyContext<'_, C>,
    search_active: bool,
) -> Option<bool> {
    let direction = match ctx.sym {
        keysyms::KEY_Up => -1,
        keysyms::KEY_Down => 1,
        _ => return None,
    };
    match ctx.key_state {
        KeyState::Pressed => {
            if search_active {
                ctx.state.launcher_search_move(direction);
            } else if ctx.state.launcher_arrow_pressed(direction) {
                ctx.state.launcher_move_selection(direction);
            }
        }
        KeyState::Released if !search_active => ctx.state.launcher_arrow_released(direction),
        KeyState::Released => {}
    }
    Some(true)
}

fn handle_launcher_editing<C: InputContext>(
    ctx: &mut KeyContext<'_, C>,
    search_active: bool,
) -> bool {
    let selection = selection_mode(ctx.modifiers);
    match ctx.sym {
        keysyms::KEY_Return | keysyms::KEY_KP_Enter => {
            ctx.state.launcher_activate();
            true
        }
        keysyms::KEY_Escape => {
            if !ctx.state.launcher_search_escape() {
                ctx.state.launcher_close();
            }
            true
        }
        keysyms::KEY_BackSpace => {
            let search = ctx.state.launcher_search_text_mut();
            if ctx.modifiers.ctrl {
                search.delete_word();
            } else {
                search.backspace();
            }
            true
        }
        keysyms::KEY_Delete | keysyms::KEY_KP_Delete if search_active => {
            ctx.state.launcher_search_text_mut().delete();
            true
        }
        keysyms::KEY_Home | keysyms::KEY_KP_Home if search_active => {
            ctx.state.launcher_search_text_mut().home(selection);
            true
        }
        keysyms::KEY_End | keysyms::KEY_KP_End if search_active => {
            ctx.state.launcher_search_text_mut().end(selection);
            true
        }
        keysyms::KEY_a | keysyms::KEY_A
            if search_active && ctx.modifiers.ctrl && !ctx.modifiers.logo && !ctx.modifiers.alt =>
        {
            ctx.state.launcher_search_text_mut().select_all();
            true
        }
        _ => false,
    }
}

pub(crate) fn handle_launcher<C: InputContext>(
    ctx: &mut KeyContext<'_, C>,
    handle: &KeysymHandle<'_>,
) -> bool {
    if !ctx.state.launcher_is_visible() {
        return false;
    }

    let search_active = ctx.state.launcher_search_is_active();
    if let Some(handled) = handle_launcher_arrow(ctx, search_active) {
        return handled;
    }
    if ctx.key_state != KeyState::Pressed {
        return false;
    }
    if handle_launcher_editing(ctx, search_active) {
        return true;
    }

    let modifiers = ctx.modifiers;
    if search_active && !modifiers.logo && !modifiers.alt {
        let caret_move = match ctx.sym {
            keysyms::KEY_Left | keysyms::KEY_KP_Left => Some(-1),
            keysyms::KEY_Right | keysyms::KEY_KP_Right => Some(1),
            _ => None,
        };
        if let Some(direction) = caret_move {
            let unit = if modifiers.ctrl {
                CaretUnit::Word
            } else {
                CaretUnit::Character
            };
            ctx.state.launcher_search_text_mut().move_caret(
                direction,
                unit,
                selection_mode(modifiers),
            );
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
                        let direction = if backwards {
                            common::enums::SwitcherDirection::Backward
                        } else {
                            common::enums::SwitcherDirection::Forward
                        };
                        ctx.state.cycle_alt_tab(direction);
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
