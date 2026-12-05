mod bus;
mod bus_io;
mod state;

#[cfg(test)]
mod tests;

pub use bus::Bus;
pub use common::protocol::{
    ActiveWindowInfo, BusError, BusErrorCode, Control, Envelope, Event, Incoming, Kind, Message,
<<<<<<< HEAD
    MessageId, PeerName, ProtocolError, Request, Response, Target, Topic, WindowAction,
    WindowTarget, CONFIG_RELOAD_TOPIC, IME_TOPIC, PROTOCOL_VERSION,
=======
    MessageId, PeerName, PointerState, ProtocolError, Request, Response, Target, Topic,
    WindowAction, WindowTarget, CONFIG_RELOAD_TOPIC, IME_TOPIC, PROTOCOL_VERSION,
>>>>>>> refs/remotes/origin/main
};
