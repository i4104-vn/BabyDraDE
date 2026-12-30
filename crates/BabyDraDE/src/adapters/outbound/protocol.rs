use common::constants::application::BABYDRA_APPLICATION_ID;
use common::enums::PointerLockState;
use services::protocol::{
    Bus, Event, Incoming, PointerState, CONFIG_RELOAD_TOPIC, IME_TOPIC, LOCK_TOPIC,
};
use std::{io, sync::OnceLock};

pub(crate) fn bus() -> io::Result<&'static Bus> {
    static BUS: OnceLock<Bus> = OnceLock::new();

    if let Some(bus) = BUS.get() {
        return Ok(bus);
    }

    let bus = Bus::connect(BABYDRA_APPLICATION_ID)?;
    for topic in [CONFIG_RELOAD_TOPIC, IME_TOPIC, LOCK_TOPIC] {
        bus.subscribe(topic)?;
    }

    let _ = BUS.set(bus);
    BUS.get()
        .ok_or_else(|| io::Error::other("protocol bus unavailable"))
}

pub(crate) fn is_compositor_connected() -> bool {
    bus().is_ok()
}

pub(crate) fn notify_lock_exiting() -> bool {
    let Ok(bus) = bus() else {
        return false;
    };
    bus.request(
        "wm",
        &common::protocol::Request::LockTransition { exiting: true },
    )
    .is_ok()
}

pub(crate) fn set_pointer_hidden_locked(lock_state: PointerLockState) -> bool {
    let Ok(bus) = bus() else {
        return false;
    };
    let state = match lock_state {
        PointerLockState::Locked => PointerState::HiddenLocked,
        PointerLockState::Unlocked => PointerState::Normal,
    };
    bus.request(
        "wm",
        &common::protocol::Request::PointerControl {
            state,
            position: None,
        },
    )
    .is_ok()
}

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
