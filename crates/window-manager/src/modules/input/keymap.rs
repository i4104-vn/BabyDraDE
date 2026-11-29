
pub(crate) use super::InputContext;

pub(crate) fn spawn_command(state: &impl InputContext, command: String) {
    state.launch_command(command);
}

pub(crate) mod matcher {

    use smithay::input::keyboard::ModifiersState;

    use crate::core::shortcuts::Mods;

    use super::super::InputContext;

    pub(crate) fn to_mods(modifiers: &ModifiersState) -> Mods {
        Mods {
            shift: modifiers.shift,
            ctrl: modifiers.ctrl,
            alt: modifiers.alt,
            win: modifiers.logo,
        }
    }

    pub(crate) fn command_for(
        state: &impl InputContext,
        modifiers: &ModifiersState,
        keysym: u32,
    ) -> Option<String> {
        state.shortcut_command(to_mods(modifiers), keysym)
    }
}
