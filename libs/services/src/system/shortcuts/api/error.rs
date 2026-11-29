
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutError {
    InvalidOwner,
    Io(String),
    InvalidManifest(String),
    Failed(String),
}

impl fmt::Display for ShortcutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOwner => f.write_str("shortcut owner must not be empty"),
            Self::Io(message) => write!(f, "shortcut bus I/O error: {message}"),
            Self::InvalidManifest(message) => write!(f, "invalid shortcut response: {message}"),
            Self::Failed(message) => write!(f, "shortcut request failed: {message}"),
        }
    }
}

impl std::error::Error for ShortcutError {}
