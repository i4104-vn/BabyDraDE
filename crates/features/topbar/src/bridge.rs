use std::{
    cell::RefCell,
    io,
<<<<<<< HEAD
=======
    rc::Rc,
>>>>>>> refs/remotes/origin/main
    sync::{
        atomic::{AtomicBool, Ordering},
        OnceLock,
    },
};

<<<<<<< HEAD
use services::protocol::{Bus, Event, Incoming, Request, WindowAction, IME_TOPIC};

pub const OWNER: &str = "org.babydrade.topbar";

=======
use services::protocol::{Bus, Event, Incoming, PointerState, Request, WindowAction, IME_TOPIC};

pub const OWNER: &str = "org.babydrade.topbar";

type ImeListener = Rc<dyn Fn(&Event)>;

>>>>>>> refs/remotes/origin/main
static IME_SUBSCRIBED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static IME_EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
<<<<<<< HEAD
=======
    static IME_LISTENERS: RefCell<Vec<ImeListener>> = const { RefCell::new(Vec::new()) };
>>>>>>> refs/remotes/origin/main
}

fn bus() -> io::Result<&'static Bus> {
    static BUS: OnceLock<Bus> = OnceLock::new();
    if let Some(bus) = BUS.get() {
        return Ok(bus);
    }
    let bus = Bus::connect(OWNER)?;
    let _ = BUS.set(bus);
    BUS.get()
        .ok_or_else(|| io::Error::other("protocol bus unavailable"))
}

fn decode_ime(incoming: Incoming) -> Option<Event> {
    match incoming {
        Incoming::Event(message) => match message.decode::<Event>().ok()? {
            event @ Event::ImeStateChanged { .. } => Some(event),
            _ => None,
        },
        _ => None,
    }
}

pub fn window_action(action: WindowAction) {
    if let Ok(bus) = bus() {
        let _ = bus.request("wm", &Request::WindowAction { action });
    }
}

<<<<<<< HEAD
=======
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

>>>>>>> refs/remotes/origin/main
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

pub fn drain() {
    let _ = subscribe_ime();
    let Ok(bus) = bus() else {
        return;
    };
    for incoming in bus.drain() {
        if let Some(event) = decode_ime(incoming) {
<<<<<<< HEAD
            IME_EVENTS.with(|slot| slot.borrow_mut().push(event));
=======
            IME_EVENTS.with(|slot| slot.borrow_mut().push(event.clone()));
            let listeners = IME_LISTENERS.with(|slot| slot.borrow().clone());
            for listener in listeners {
                listener(&event);
            }
>>>>>>> refs/remotes/origin/main
        }
    }
}

<<<<<<< HEAD
=======
/// Registers a main-thread callback for every `ImeStateChanged` bus event.
pub fn on_ime_event(callback: impl Fn(&Event) + 'static) {
    IME_LISTENERS.with(|slot| slot.borrow_mut().push(Rc::new(callback)));
}

>>>>>>> refs/remotes/origin/main
pub fn subscribe_ime() -> io::Result<()> {
    if IME_SUBSCRIBED.load(Ordering::Relaxed) {
        return Ok(());
    }
    bus()?.subscribe(IME_TOPIC)?;
    IME_SUBSCRIBED.store(true, Ordering::Relaxed);
    Ok(())
}

pub fn poll_ime_events() -> Vec<Event> {
    IME_EVENTS.with(|slot| std::mem::take(&mut *slot.borrow_mut()))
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
