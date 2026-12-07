use std::error::Error;
use std::fmt;

use crate::domain::lock::LockError;

#[derive(Debug)]
pub enum ApplicationError {
    Lock(LockError),
    LockScreenUnavailable,
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lock(error) => write!(formatter, "{error}"),
            Self::LockScreenUnavailable => {
                formatter.write_str("lock screen surface is unavailable")
            }
        }
    }
}

impl Error for ApplicationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Lock(error) => Some(error),
            Self::LockScreenUnavailable => None,
        }
    }
}

impl From<LockError> for ApplicationError {
    fn from(error: LockError) -> Self {
        Self::Lock(error)
    }
}
