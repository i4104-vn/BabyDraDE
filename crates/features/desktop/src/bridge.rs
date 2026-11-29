
use std::cell::RefCell;

use services::protocol::{Bus, Event, Incoming, CONFIG_RELOAD_TOPIC};

const OWNER: &str = "org.babydrade.desktop";

thread_local! {
    static BUS: RefCell<Option<Bus>> = const { RefCell::new(None) };
}

fn ensure_bus() -> bool {
    BUS.with(|slot| {
        let mut bus = slot.borrow_mut();
        if bus.is_none() {
            match Bus::connect(OWNER) {
                Ok(client) => {
                    if let Err(err) = client.subscribe(CONFIG_RELOAD_TOPIC) {
                        tracing::warn!("cannot subscribe to config reload: {err}");
                    }
                    *bus = Some(client);
                }
                Err(err) => {
                    tracing::debug!("protocol bus not ready yet: {err}");
                    return false;
                }
            }
        }
        true
    })
}

pub fn take_reload() -> bool {
    if !ensure_bus() {
        return false;
    }
    BUS.with(|slot| {
        let bus = slot.borrow();
        let Some(client) = bus.as_ref() else {
            return false;
        };
        client.drain().into_iter().any(|incoming| {
            matches!(incoming, Incoming::Event(message)
                if message.decode::<Event>().ok() == Some(Event::ConfigReloaded))
        })
    })
}
