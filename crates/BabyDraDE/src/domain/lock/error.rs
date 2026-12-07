use std::fmt;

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
