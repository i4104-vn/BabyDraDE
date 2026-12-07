#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    Shutdown = 0,
    Reboot = 1,
    Sleep = 2,
    Logout = 3,
}

impl PowerAction {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Shutdown),
            1 => Some(Self::Reboot),
            2 => Some(Self::Sleep),
            3 => Some(Self::Logout),
            _ => None,
        }
    }

    pub fn systemctl_arg(self) -> Option<&'static str> {
        match self {
            Self::Shutdown => Some("poweroff"),
            Self::Reboot => Some("reboot"),
            Self::Sleep => Some("suspend"),
            Self::Logout => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_indexes_map_to_the_expected_actions() {
        assert_eq!(PowerAction::from_index(0), Some(PowerAction::Shutdown));
        assert_eq!(PowerAction::from_index(1), Some(PowerAction::Reboot));
        assert_eq!(PowerAction::from_index(2), Some(PowerAction::Sleep));
        assert_eq!(PowerAction::from_index(3), Some(PowerAction::Logout));
        assert_eq!(PowerAction::from_index(4), None);
    }

    #[test]
    fn systemctl_verbs_match_the_systemd_commands() {
        assert_eq!(PowerAction::Shutdown.systemctl_arg(), Some("poweroff"));
        assert_eq!(PowerAction::Reboot.systemctl_arg(), Some("reboot"));
        assert_eq!(PowerAction::Sleep.systemctl_arg(), Some("suspend"));
        assert_eq!(PowerAction::Logout.systemctl_arg(), None);
    }
}
