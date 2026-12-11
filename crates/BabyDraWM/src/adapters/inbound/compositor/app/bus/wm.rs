use super::{
    flush::flush_peers,
    host::WmSource,
    peer::{drain_peer, PeerReadError},
};
use crate::{
    adapters::inbound::compositor::app::state::CalloopData, adapters::inbound::ipc::PeerId,
};
use smithay::reexports::calloop::{generic::NoIoDrop, LoopHandle, PostAction};
use std::io;
use tracing::{error, warn};

pub(super) fn wm_callback(
    handle: &LoopHandle<'_, CalloopData>,
    wm_id: PeerId,
    source: &mut NoIoDrop<WmSource>,
    data: &mut CalloopData,
) -> io::Result<PostAction> {
    let conn = source.conn.clone();
    match drain_peer(&conn, wm_id, data) {
        Ok(()) => {}
        Err(PeerReadError::Closed) => {
            warn!("protocol wm endpoint disconnected");
            drop_wm(handle, wm_id, data);
            return Ok(PostAction::Remove);
        }
        Err(PeerReadError::Failed(error)) => {
            error!("protocol wm endpoint read failed: {error}");
            drop_wm(handle, wm_id, data);
            return Ok(PostAction::Remove);
        }
    }

    flush_peers(data);
    Ok(PostAction::Continue)
}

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
