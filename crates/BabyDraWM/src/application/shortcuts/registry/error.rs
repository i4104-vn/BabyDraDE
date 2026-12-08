use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistrationError {
    InvalidCombo(String),
    InvalidTarget(String),
}

impl fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCombo(combo) => write!(f, "invalid shortcut combo: {combo:?}"),
            Self::InvalidTarget(message) => write!(f, "invalid shortcut target: {message}"),
        }
    }
}

impl std::error::Error for RegistrationError {}
