use std::fmt;

use crate::model::{EngineId, MethodId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImeError {
    DuplicateEngine(EngineId),
    UnknownEngine(EngineId),
    UnknownMethod(MethodId),
    UnsupportedMethod {
        language: EngineId,
        method: MethodId,
    },
}

impl fmt::Display for ImeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateEngine(id) => write!(f, "input engine `{id}` is already registered"),
            Self::UnknownEngine(id) => write!(f, "unknown input engine `{id}`"),
            Self::UnknownMethod(id) => write!(f, "unknown input method `{id}`"),
            Self::UnsupportedMethod { language, method } => {
                write!(
                    f,
                    "method `{method}` is not supported by engine `{language}`"
                )
            }
        }
    }
}

impl std::error::Error for ImeError {}
