use crate::system::shortcuts::error::ShortcutError;
use common::protocol::{ProtocolError, Response};
use std::io;

pub(crate) fn io_error(error: io::Error) -> ShortcutError {
    ShortcutError::Io(error.to_string())
}

pub(super) fn failure(error: &ProtocolError) -> ShortcutError {
    match error {
        ProtocolError::Failed(message) => ShortcutError::Failed(message.clone()),
        other => ShortcutError::Failed(format!("{other:?}")),
    }
}

pub(super) fn unexpected(response: &Response) -> ShortcutError {
    ShortcutError::Failed(format!("unexpected response: {response:?}"))
}
