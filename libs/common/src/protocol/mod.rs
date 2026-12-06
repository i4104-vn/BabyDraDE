use std::time::Duration;

pub mod codec;
pub mod envelope;
pub mod models;
pub mod socket;
pub mod writer;

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

pub const PEERS_TOPIC: &str = "bus/peers";

pub const CONFIG_RELOAD_TOPIC: &str = "config/reload";

pub const IME_TOPIC: &str = "ime/state";

pub const LOCK_TOPIC: &str = "system/lock";

pub use codec::{decode, encode, CodecError, LineBuffer};
pub use envelope::{
    BusError, BusErrorCode, Control, Envelope, Incoming, Kind, Message, MessageId, PeerId,
    PeerName, Target, Topic, PROTOCOL_VERSION,
};
pub use models::{
    ActiveWindowInfo, Event, PointerState, ProtocolError, Request, Response, WindowAction,
    WindowTarget,
};
pub use socket::{abstract_addr, connect, verify_peer};
pub use writer::Writer;
