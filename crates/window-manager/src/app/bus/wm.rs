use std::io;

use crate::{
    app::state::CalloopData,
    protocol::{connection::ReadResult, PeerId},
};
use smithay::reexports::calloop::{generic::NoIoDrop, LoopHandle, PostAction};
use tracing::{error, warn};

use super::{flush_peers, WmSource};

/// Routes frames from the local WM endpoint into the shared router.
///
/// # Note
/// Drops the WM registration on a closed or failed read.
pub(super) fn wm_callback(
    handle: &LoopHandle<'_, CalloopData>,
    wm_id: PeerId,
    source: &mut NoIoDrop<WmSource>,
    data: &mut CalloopData,
) -> io::Result<PostAction> {
    let conn = source.conn.clone();
    loop {
        let result = conn.borrow_mut().read_available();
        match result {
            Ok(ReadResult::Messages(messages)) => {
                for envelope in messages {
                    data.bus.router.route(wm_id, envelope);
                }
            }
            Ok(ReadResult::WouldBlock) => break,
            Ok(ReadResult::Closed) => {
                warn!("protocol wm endpoint disconnected");
                drop_wm(handle, wm_id, data);
                return Ok(PostAction::Remove);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
            Err(error) => {
                error!("protocol wm endpoint read failed: {error}");
                drop_wm(handle, wm_id, data);
                return Ok(PostAction::Remove);
            }
        }
    }

    flush_peers(data);
    Ok(PostAction::Continue)
}

/// Tears down the local WM endpoint and its event-loop registration.
///
/// # Note
/// Warns when the WM disconnects with a pending outbox.
fn drop_wm(handle: &LoopHandle<'_, CalloopData>, wm_id: PeerId, data: &mut CalloopData) {
    data.bus.router.remove(wm_id);
    if let Some((token, conn, stream)) = data.bus.wm.take() {
        if conn.borrow().has_outbox() {
            warn!("protocol wm endpoint disconnected with a pending outbox");
        }
        let _ = stream.shutdown(std::net::Shutdown::Both);
        handle.remove(token);
    }
}
