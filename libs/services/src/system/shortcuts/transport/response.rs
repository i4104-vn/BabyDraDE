
use std::collections::VecDeque;
use std::time::Instant;

use common::protocol::{Incoming, Message, MessageId, ProtocolError, Response};

use crate::protocol::Bus;
use crate::system::shortcuts::error::ShortcutError;

use super::error::{failure, unexpected};
use super::state::REPLY_TIMEOUT;

fn is_response_for(message: &Message, id: MessageId) -> bool {
    message.id == id
        || message
            .decode::<Response>()
            .map(|response| response.request_id() == id)
            .unwrap_or(false)
}

fn decode_response(message: &Message) -> Result<Response, ShortcutError> {
    message
        .decode::<Response>()
        .map_err(|error| ShortcutError::InvalidManifest(error.to_string()))
}

pub(crate) fn await_response(
    bus: &Bus,
    deferred: &mut VecDeque<Incoming>,
    id: MessageId,
) -> Result<Response, ShortcutError> {
    let deadline = Instant::now()
        .checked_add(REPLY_TIMEOUT)
        .unwrap_or_else(Instant::now);
    loop {
        let matched = deferred.iter().position(|incoming| match incoming {
            Incoming::Response(message) => is_response_for(message, id),
            _ => false,
        });
        if let Some(index) = matched {
            if let Some(Incoming::Response(message)) = deferred.remove(index) {
                return decode_response(&message);
            }
        }

        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(ShortcutError::Failed(format!(
                "timed out waiting for response to request {id}"
            )));
        }
        match bus.recv_timeout(remaining) {
            Some(Incoming::Response(message)) if is_response_for(&message, id) => {
                return decode_response(&message)
            }
            Some(Incoming::Timeout { id: timed, target }) if timed == id => Err(
                ShortcutError::Failed(format!("request {id} to {target} timed out")),
            ),
            Some(incoming @ Incoming::Error(_)) => {
                let detail = match &incoming {
                    Incoming::Error(error) => error.to_string(),
                    _ => String::new(),
                };
                deferred.push_back(incoming);
                Err(ShortcutError::Failed(detail))
            }
            Some(Incoming::Disconnected) => Err(ShortcutError::Failed(
                "shortcut bus disconnected".to_string(),
            )),
            Some(other) => {
                deferred.push_back(other);
                continue;
            }
            None => Err(ShortcutError::Failed(format!(
                "timed out waiting for response to request {id}"
            ))),
        }?;
    }
}

pub(crate) fn into_ack(response: Response) -> Result<(), ShortcutError> {
    match response {
        Response::Ok { .. } => Ok(()),
        Response::Error { error, .. } => Err(failure(&error)),
        other => Err(unexpected(&other)),
    }
}

pub(crate) fn into_removal(response: Response) -> Result<bool, ShortcutError> {
    match response {
        Response::Ok { .. } => Ok(true),
        Response::Error {
            error: ProtocolError::NotFound,
            ..
        } => Ok(false),
        Response::Error { error, .. } => Err(failure(&error)),
        other => Err(unexpected(&other)),
    }
}

pub(crate) fn into_entries(
    response: Response,
) -> Result<Vec<(String, common::ShortcutBinding)>, ShortcutError> {
    match response {
        Response::Shortcuts { entries, .. } => Ok(entries),
        Response::Error { error, .. } => Err(failure(&error)),
        other => Err(unexpected(&other)),
    }
}
