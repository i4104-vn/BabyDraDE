use std::io;
use std::sync::OnceLock;

use services::protocol::{Bus, Event, Incoming, Request, WindowAction};

pub const OWNER: &str = "org.babydrade.topbar";

fn bus() -> io::Result<&'static Bus> {
    static BUS: OnceLock<io::Result<Bus>> = OnceLock::new();
    BUS.get_or_init(|| Bus::connect(OWNER))
        .as_ref()
        .map_err(|error| io::Error::new(error.kind(), error.to_string()))
}

/// Sends a window action request to the window manager over the bus.
pub fn window_action(action: WindowAction) {
    if let Ok(bus) = bus() {
        let _ = bus.request("wm", &Request::WindowAction { action });
    }
}

/// Drains bus messages and decodes those carrying topbar events.
pub fn poll_events() -> Vec<Event> {
    let Ok(bus) = bus() else {
        return Vec::new();
    };
    bus.drain()
        .into_iter()
        .filter_map(|incoming| match incoming {
            Incoming::Event(message) => message.decode::<Event>().ok(),
            _ => None,
        })
        .collect()
}

/// Discards all pending bus messages.
pub fn drain() {
    if let Ok(bus) = bus() {
        let _ = bus.drain();
    }
}
