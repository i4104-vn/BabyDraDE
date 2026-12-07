pub mod connection;
pub mod router;
pub mod sender;
pub mod socket;

#[cfg(test)]
mod tests;

pub use common::protocol::{
    verify_peer, ActiveWindowInfo, Envelope, Event, Kind, Message, MessageId, PeerId, PointerState,
    ProtocolError, Request, Response, WindowAction, WindowTarget, CONFIG_RELOAD_TOPIC, IME_TOPIC,
    LOCK_TOPIC,
};
pub use router::Router;
pub use sender::BusSender;
