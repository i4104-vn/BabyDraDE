use super::super::InputContext;
use super::focus::{cycle_window_focus, focus_window};
pub(crate) use common::KeyboardAction;
use smithay::input::keyboard::{keysyms, ModifiersState};
use smithay::utils::Serial;
use tracing::info;

pub(crate) fn check_key_shortcut(modifiers: &ModifiersState, sym: u32) -> Option<KeyboardAction> {
    if (modifiers.logo && sym == keysyms::KEY_Escape)
        || (modifiers.logo && modifiers.shift && (sym == keysyms::KEY_q || sym == keysyms::KEY_Q))
        || (modifiers.ctrl && modifiers.alt && sym == keysyms::KEY_BackSpace)
    {
        return Some(KeyboardAction::QuitCompositor);
    }

    if modifiers.logo
        && !modifiers.shift
        && !modifiers.ctrl
        && !modifiers.alt
        && sym == keysyms::KEY_space
    {
        return Some(KeyboardAction::ToggleLauncher);
    }

    if modifiers.logo
        && modifiers.shift
        && !modifiers.ctrl
        && !modifiers.alt
        && (sym == keysyms::KEY_s || sym == keysyms::KEY_S)
    {
        return Some(KeyboardAction::Screenshot);
    }

    if modifiers.logo
        && !modifiers.shift
        && !modifiers.ctrl
        && !modifiers.alt
        && (sym == keysyms::KEY_i || sym == keysyms::KEY_I)
    {
        return Some(KeyboardAction::ToggleSettings);
    }

    if (modifiers.logo && !modifiers.shift && (sym == keysyms::KEY_q || sym == keysyms::KEY_Q))
        || (modifiers.alt && sym == keysyms::KEY_F4)
    {
        return Some(KeyboardAction::CloseActiveWindow);
    }

    if modifiers.logo && !modifiers.shift && (sym == keysyms::KEY_l || sym == keysyms::KEY_L) {
        return Some(KeyboardAction::LockScreen);
    }

    if modifiers.alt && (sym == keysyms::KEY_Tab || sym == keysyms::KEY_ISO_Left_Tab) {
        let backwards = modifiers.shift || sym == keysyms::KEY_ISO_Left_Tab;
        return Some(KeyboardAction::AltTabStep { backwards });
    }

    if modifiers.logo && sym == keysyms::KEY_F5 {
        return Some(KeyboardAction::ReloadConfig);
    }

    if modifiers.logo && !modifiers.shift && (sym == keysyms::KEY_m || sym == keysyms::KEY_M) {
        return Some(KeyboardAction::ToggleMaximize);
    }

    if modifiers.logo && !modifiers.shift && (sym == keysyms::KEY_h || sym == keysyms::KEY_H) {
        return Some(KeyboardAction::Minimize);
    }

    if modifiers.logo && !modifiers.shift && sym == keysyms::KEY_Return {
        return Some(KeyboardAction::ToggleFullscreen);
    }

    if modifiers.logo
        && !modifiers.alt
        && (sym == keysyms::KEY_Tab || sym == keysyms::KEY_ISO_Left_Tab)
    {
        return Some(KeyboardAction::CycleWindowFocus {
            forward: !modifiers.shift,
        });
    }

    None
}

pub(crate) fn execute_action<C: InputContext>(
    state: &mut C,
    action: KeyboardAction,
    serial: Serial,
) {
    match action {
        KeyboardAction::QuitCompositor => {
            info!("Quit shortcut pressed: Stopping BabyDraDE compositor...");
            state.stop_loop();
        }
        KeyboardAction::CloseActiveWindow => {
            if let Some(active_window) = state.active_window() {
                info!("Close shortcut pressed: Closing active window with shrink & fade animation");
                state.close_window(&active_window);
            }
        }
        KeyboardAction::LockScreen => {
            info!("Super+L pressed: locking the session");
            state.lock_screen();
        }
        KeyboardAction::ReloadConfig => {
            state.reload_shortcuts();
            state.reload_config();
        }
        KeyboardAction::ToggleLauncher => {
            info!("Super+Space pressed: toggling app launcher");
            state.launcher_toggle();
        }
        KeyboardAction::Screenshot => {
            info!("Super+Shift+S pressed: taking screenshot");
            state.trigger_screenshot();
        }
        KeyboardAction::ToggleSettings => {
            info!("Super+I pressed: opening settings panel");
            state.open_settings();
        }
        KeyboardAction::ToggleMaximize => {
            let active = state.active_window();
            if let Some(active_window) = active {
                info!("Super+M pressed: Toggling maximize on active window");
                state.toggle_maximize(&active_window);
            }
        }
        KeyboardAction::Minimize => {
            let active = state.active_window();
            if let Some(active_window) = active {
                info!("Super+H pressed: Minimizing active window");
                state.minimize_window(&active_window);
            }
        }
        KeyboardAction::ToggleFullscreen => {
            let active = state.active_window();
            if let Some(active_window) = active {
                info!("Super+Enter pressed: Toggling fullscreen on active window");
                state.toggle_fullscreen(&active_window);
            }
        }
        KeyboardAction::CycleWindowFocus { forward } => {
            cycle_window_focus(state, forward, serial);
        }
        KeyboardAction::AltTabStep { backwards } => {
            let direction = if backwards {
                common::enums::SwitcherDirection::Backward
            } else {
                common::enums::SwitcherDirection::Forward
            };
            state.cycle_alt_tab(direction);
        }
        KeyboardAction::AltTabCancel => {
            state.switcher_begin_close();
        }
        KeyboardAction::AltTabCommit => {
            let selected = state.switcher_selected_window();
            if let Some(window) = selected {
                state.unminimize_window(&window);
                focus_window(state, &window, serial);
            }
            state.switcher_begin_close();
        }
    }
}
