use std::fmt;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LockState {
    #[default]
    Idle,
    Requested,
    Active,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockAuthenticationOutcome {
    Granted,
    Denied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockKeyboardRole {
    Primary,
    Secondary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockView {
    Media,
    Password,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockEntryReveal {
    Reveal,
    KeepHidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryRefreshMode {
    Force,
    PollIfDue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockError {
    AlreadyActive,
}

impl fmt::Display for LockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyActive => formatter.write_str("lock screen is already active"),
        }
    }
}

impl std::error::Error for LockError {}
