use services::protocol::{Bus, Event, PointerState, Request, WindowAction};
use std::{cell::RefCell, io, rc::Rc};

pub const OWNER: &str = crate::adapters::outbound::protocol::bus::OWNER;

type ImeListener = Rc<dyn Fn(&Event)>;

thread_local! {
    static IME_LISTENERS: RefCell<Vec<ImeListener>> = const { RefCell::new(Vec::new()) };
}

fn bus() -> io::Result<&'static Bus> {
    crate::adapters::outbound::protocol::bus::bus()
}

pub fn window_action(action: WindowAction) {
    if let Ok(bus) = bus() {
        let _ = bus.request("wm", &Request::WindowAction { action });
    }
}

pub fn set_pointer_state(state: PointerState) {
    set_pointer_state_at(state, None);
}

pub fn set_pointer_state_at(state: PointerState, position: Option<(f64, f64)>) {
    match bus() {
        Ok(bus) => {
            if let Err(err) = bus.request("wm", &Request::PointerControl { state, position }) {
                tracing::warn!("failed to send pointer control {state:?}: {err}");
            }
        }
        Err(err) => {
            tracing::warn!("failed to connect protocol bus for pointer control {state:?}: {err}");
        }
    }
}

/// Dispatches a protocol event to the top bar listeners.
pub(crate) fn dispatch_ime_event(event: &Event) {
    if !matches!(event, Event::ImeStateChanged { .. }) {
        return;
    }

    let listeners = IME_LISTENERS.with(|slot| slot.borrow().clone());
    for listener in listeners {
        listener(event);
    }
}

/// Registers a main-thread callback for every `ImeStateChanged` bus event.
pub fn on_ime_event(callback: impl Fn(&Event) + 'static) {
    IME_LISTENERS.with(|slot| slot.borrow_mut().push(Rc::new(callback)));
}

pub fn ime_set_language(language: &str) {
    let Ok(bus) = bus() else {
        eprintln!("IME request failed: protocol bus unavailable");
        return;
    };
    let _ = bus.request(
        "wm",
        &Request::ImeSetLanguage {
            language: language.to_string(),
        },
    );
}

pub fn ime_set_method(method: &str) {
    let Ok(bus) = bus() else {
        eprintln!("IME request failed: protocol bus unavailable");
        return;
    };
    let _ = bus.request(
        "wm",
        &Request::ImeSetMethod {
            method: method.to_string(),
        },
    );
}

pub fn ime_set_charset(charset: &str) {
    let Ok(bus) = bus() else {
        eprintln!("IME request failed: protocol bus unavailable");
        return;
    };
    let _ = bus.request(
        "wm",
        &Request::ImeSetCharset {
            charset: charset.to_string(),
        },
    );
}
