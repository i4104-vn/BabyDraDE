use crate::adapters::inbound::compositor::app::state::CalloopData;
use crate::adapters::inbound::ipc::{
    connection::{Connection, ReadResult},
    PeerId,
};
use std::{cell::RefCell, io, rc::Rc};

pub(super) enum PeerReadError {
    Closed,
    Failed(io::Error),
}

pub(super) fn drain_peer(
    conn: &Rc<RefCell<Connection>>,
    id: PeerId,
    data: &mut CalloopData,
) -> Result<(), PeerReadError> {
    loop {
        let result = conn.borrow_mut().read_available();
        match result {
            Ok(ReadResult::Messages(messages)) => {
                for envelope in messages {
                    data.bus.router.route(id, envelope);
                }
            }
            Ok(ReadResult::WouldBlock) => return Ok(()),
            Ok(ReadResult::Closed) => return Err(PeerReadError::Closed),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(()),
            Err(error) => return Err(PeerReadError::Failed(error)),
        }
    }
}
