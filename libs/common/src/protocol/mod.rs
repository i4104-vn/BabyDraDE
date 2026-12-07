pub mod codec;
pub mod envelope;
pub mod models;
pub mod socket;
pub mod writer;

pub use crate::constants::protocol::{
    CONFIG_RELOAD_TOPIC, IME_TOPIC, LOCK_TOPIC, PEERS_TOPIC, PROTOCOL_VERSION, REQUEST_TIMEOUT,
    WRITE_TIMEOUT,
};
pub use codec::{decode, encode, CodecError, LineBuffer};
pub use envelope::{
    BusError, BusErrorCode, Control, Envelope, Incoming, Kind, Message, MessageId, PeerId,
    PeerName, Target, Topic,
};
pub use models::{
    ActiveWindowInfo, Event, PointerState, ProtocolError, Request, Response, WindowAction,
    WindowTarget,
};
pub use socket::{abstract_addr, connect, verify_peer};
pub use writer::Writer;
