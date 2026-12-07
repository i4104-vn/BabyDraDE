use super::lock::LockError;
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum ApplicationError {
    Lock(LockError),
    LockScreenUnavailable,
    PowerActionFailed(String),
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lock(error) => write!(formatter, "{error}"),
            Self::LockScreenUnavailable => {
                formatter.write_str("lock screen surface is unavailable")
            }
            Self::PowerActionFailed(reason) => write!(formatter, "power action failed: {reason}"),
        }
    }
}

impl Error for ApplicationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Lock(error) => Some(error),
            Self::LockScreenUnavailable | Self::PowerActionFailed(_) => None,
        }
    }
}

impl From<LockError> for ApplicationError {
    fn from(error: LockError) -> Self {
        Self::Lock(error)
    }
}
