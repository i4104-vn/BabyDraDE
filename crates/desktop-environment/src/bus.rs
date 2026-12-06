//! Shared protocol bus connection for the desktop environment.

use std::{io, sync::OnceLock};

use services::protocol::{Bus, Event, Incoming, CONFIG_RELOAD_TOPIC, IME_TOPIC, LOCK_TOPIC};

/// Protocol peer name used by the desktop environment.
pub(crate) const OWNER: &str = "org.babydrade.desktop-environment";

/// Returns the shared bus connection, creating it on first use.
pub(crate) fn bus() -> io::Result<&'static Bus> {
    static BUS: OnceLock<Bus> = OnceLock::new();

    if let Some(bus) = BUS.get() {
        return Ok(bus);
    }

    let bus = Bus::connect(OWNER)?;
    for topic in [CONFIG_RELOAD_TOPIC, IME_TOPIC, LOCK_TOPIC] {
        bus.subscribe(topic)?;
    }

    let _ = BUS.set(bus);
    BUS.get()
        .ok_or_else(|| io::Error::other("protocol bus unavailable"))
}

/// Drains protocol events for the desktop environment.
pub(crate) fn drain() -> Vec<Event> {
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
