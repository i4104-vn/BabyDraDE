use std::{fmt, io};

use crate::{
    app::state::{BabydraState, CalloopData},
    protocol::{Envelope, Kind, Message, PeerId},
};
use tracing::warn;

/// Flushes every peer's outbox, including the local WM endpoint.
///
/// # Note
/// Iterates connected clients plus the WM peer.
pub(super) fn flush_peers(data: &mut CalloopData) {
    let ids: Vec<PeerId> = data
        .bus
        .clients
        .keys()
        .copied()
        .chain(std::iter::once(data.bus.wm_id))
        .collect();

    for id in ids {
        flush_peer(id, data);
    }
}

/// Routes a single peer's outbox to its connection or local dispatch.
///
/// # Note
/// Local WM envelopes are dispatched in-process; client envelopes are queued and flushed.
fn flush_peer(id: PeerId, data: &mut CalloopData) {
    let envelopes = data.bus.router.take_outbox(id);
    if envelopes.is_empty() {
        return;
    }

    if id == data.bus.wm_id {
        dispatch_local(envelopes, &mut data.state);
        return;
    }

    let Some(conn) = data.bus.clients.get(&id).map(|client| client.conn.clone()) else {
        return;
    };
    let mut borrowed = conn.borrow_mut();
    for envelope in &envelopes {
        if let Err(error) = borrowed.queue(envelope) {
            warn_peer(id, "queue", error);
        }
    }
    if let Err(error) = borrowed.flush() {
        if error.kind() != io::ErrorKind::WouldBlock {
            warn_peer(id, "flush", error);
        }
    }
}

/// Dispatches locally addressed request envelopes through the bridge.
///
/// # Note
/// Non-request envelopes are ignored.
fn dispatch_local(envelopes: Vec<Envelope>, state: &mut BabydraState) {
    for envelope in envelopes {
        if envelope.kind == Kind::Request {
            let message = Message::from_envelope(envelope);
            crate::app::bridge::dispatch(message, state);
        }
    }
}

/// Logs a peer I/O failure for the given action.
///
/// # Note
/// Generic over any displayable error type.
fn warn_peer<E: fmt::Display>(id: PeerId, action: &str, error: E) {
    warn!("failed to {action} protocol peer {id}: {error}");
}
