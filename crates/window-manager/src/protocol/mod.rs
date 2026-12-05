pub mod connection;
pub mod router;
pub mod sender;
pub mod socket;

#[cfg(test)]
mod tests;

pub use common::protocol::{
    abstract_addr, codec, connect, decode, encode, envelope, models, verify_peer, writer,
    ActiveWindowInfo, BusError, BusErrorCode, CodecError, Control, Envelope, Event, Incoming, Kind,
<<<<<<< HEAD
    LineBuffer, Message, MessageId, PeerId, PeerName, ProtocolError, Request, Response, Target,
    Topic, WindowAction, WindowTarget, Writer, CONFIG_RELOAD_TOPIC, IME_TOPIC, PEERS_TOPIC,
    PROTOCOL_VERSION, REQUEST_TIMEOUT,
=======
    LineBuffer, Message, MessageId, PeerId, PeerName, PointerState, ProtocolError, Request,
    Response, Target, Topic, WindowAction, WindowTarget, Writer, CONFIG_RELOAD_TOPIC, IME_TOPIC,
    PEERS_TOPIC, PROTOCOL_VERSION, REQUEST_TIMEOUT,
>>>>>>> refs/remotes/origin/main
};
pub use connection::{Connection, ReadResult};
pub use router::Router;
pub use sender::BusSender;
