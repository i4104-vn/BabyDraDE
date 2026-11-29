use std::{cell::RefCell, io, os::unix::net::UnixListener, rc::Rc};

use crate::{
    app::state::CalloopData,
    protocol::{
        connection::{Connection, ReadResult},
        verify_peer, PeerId,
    },
};
use smithay::reexports::calloop::{
    generic::{Generic, NoIoDrop},
    Interest, LoopHandle, Mode, PostAction,
};
use tracing::warn;

use super::{flush_peers, Client, ClientSource};

/// Accepts, verifies, and registers inbound protocol client sockets.
///
/// # Note
/// Runs level-triggered on the listener, draining until `WouldBlock`.
pub(super) fn accept_clients(
    handle: &LoopHandle<'_, CalloopData>,
    source: &mut NoIoDrop<UnixListener>,
    data: &mut CalloopData,
) -> io::Result<PostAction> {
    loop {
        let (stream, _) = match source.accept() {
            Ok(pair) => pair,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
            Err(error) => {
                warn!("failed to accept protocol client: {error}");
                break;
            }
        };

        if let Err(error) = verify_peer(&stream) {
            warn!("rejected protocol client: {error}");
            continue;
        }
        if let Err(error) = stream.set_nonblocking(true) {
            warn!("failed to configure protocol client: {error}");
            continue;
        }

        let id = data.bus.router.add_connection();
        let conn_stream = match stream.try_clone() {
            Ok(clone) => clone,
            Err(error) => {
                warn!("failed to clone protocol client stream: {error}");
                data.bus.router.remove(id);
                continue;
            }
        };
        let conn = Rc::new(RefCell::new(Connection::new(conn_stream)));
        let stream = Rc::new(stream);
        let client_source = ClientSource {
            stream: stream.clone(),
            conn: conn.clone(),
        };

        let client_weak = handle.downgrade();
        match handle.insert_source(
            Generic::new(client_source, Interest::BOTH, Mode::Edge),
            move |_, source, data| {
                let Some(client_handle) = client_weak.upgrade() else {
                    return Ok(PostAction::Continue);
                };
                client_callback(&client_handle, id, source, data)
            },
        ) {
            Ok(token) => {
                data.bus.clients.insert(
                    id,
                    Client {
                        token,
                        conn,
                        stream,
                    },
                );
            }
            Err(error) => {
                warn!("failed to register protocol client: {error}");
                data.bus.router.remove(id);
            }
        }
    }

    flush_peers(data);
    Ok(PostAction::Continue)
}

/// Routes frames from a registered protocol client into the shared router.
///
/// # Note
/// Drops the client on a closed or failed read.
fn client_callback(
    handle: &LoopHandle<'_, CalloopData>,
    id: PeerId,
    source: &mut NoIoDrop<ClientSource>,
    data: &mut CalloopData,
) -> io::Result<PostAction> {
    let conn = source.conn.clone();
    loop {
        let result = conn.borrow_mut().read_available();
        match result {
            Ok(ReadResult::Messages(messages)) => {
                for envelope in messages {
                    data.bus.router.route(id, envelope);
                }
            }
            Ok(ReadResult::WouldBlock) => break,
            Ok(ReadResult::Closed) => {
                remove_client(handle, id, data, "closed");
                return Ok(PostAction::Remove);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
            Err(error) => {
                warn!("protocol client {id} read failed: {error}");
                remove_client(handle, id, data, "error");
                return Ok(PostAction::Remove);
            }
        }
    }

    flush_peers(data);
    Ok(PostAction::Continue)
}

/// Removes a protocol client and tears down its event-loop registration.
///
/// # Note
/// Shuts down the socket before dropping the registration token.
fn remove_client(
    handle: &LoopHandle<'_, CalloopData>,
    id: PeerId,
    data: &mut CalloopData,
    reason: &str,
) {
    warn!("protocol client {id} disconnected ({reason})");
    data.bus.router.remove(id);
    if let Some(client) = data.bus.clients.remove(&id) {
        let _ = client.stream.shutdown(std::net::Shutdown::Both);
        handle.remove(client.token);
    }
}
