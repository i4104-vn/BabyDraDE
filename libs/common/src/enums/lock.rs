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
