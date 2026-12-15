use super::state::{active_state, ActiveState};
use crate::protocol::{Bus, Event, Incoming, Request, Response};
use crate::system::window::{refresh_due, ActiveWindowInfo};
use std::io;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const CONNECT_INTERVAL: Duration = Duration::from_secs(2);

fn bus() -> io::Result<&'static Bus> {
    static BUS: OnceLock<Bus> = OnceLock::new();
    if BUS.get().is_none() {
        let _ = BUS.set(Bus::connect("org.babydrade.services")?);
    }
    BUS.get()
        .ok_or_else(|| io::Error::other("protocol bus unavailable"))
}

pub(super) fn ensure_active_watcher(state: &mut ActiveState, now: Instant) {
    if state.watcher_pending || !refresh_due(state.watcher_at, now, CONNECT_INTERVAL) {
        return;
    }
    state.watcher_at = Some(now);
    let spawned = common::threading::spawn_named("babydra-active-watcher", watcher_loop);
    match spawned {
        Ok(_) => state.watcher_pending = true,
        Err(_) => {
            state.watcher_pending = false;
            state.watcher_at = None;
        }
    }
}

fn watcher_loop() {
    let Ok(bus) = bus() else {
        watcher_stopped();
        return;
    };
    if bus.subscribe("window.active").is_err() {
        watcher_stopped();
        return;
    }
    let _ = bus.request("wm", &Request::ActiveWindow);
    let _ = bus.request("wm", &Request::WindowList);
    let mut windows_requested_at = Instant::now();
    loop {
        match bus.recv_timeout(Duration::from_secs(1)) {
            Some(Incoming::Event(message)) if message.topic.as_deref() == Some("window.active") => {
                if let Ok(Event::ActiveWindowChanged { info }) = message.decode::<Event>() {
                    set_bus_info(Some(info));
                }
            }
            Some(Incoming::Response(message)) => {
                if let Ok(response) = message.decode::<Response>() {
                    match response {
                        Response::ActiveWindow { info, .. } => set_bus_info(info),
                        Response::WindowList { windows, .. } => set_windows(windows),
                        _ => {}
                    }
                }
            }
            Some(Incoming::Disconnected) => {
                watcher_stopped();
                break;
            }
            None if windows_requested_at.elapsed() >= Duration::from_secs(2) => {
                windows_requested_at = Instant::now();
                let _ = bus.request("wm", &Request::WindowList);
            }
            _ => {}
        }
    }
}

fn set_bus_info(info: Option<ActiveWindowInfo>) {
    let mut state = active_state().lock().unwrap_or_else(|err| {
        tracing::warn!("active window state lock poisoned; recovering");
        err.into_inner()
    });
    state.bus_info = info;
}

fn set_windows(windows: Vec<ActiveWindowInfo>) {
    let mut state = active_state().lock().unwrap_or_else(|err| {
        tracing::warn!("active window state lock poisoned; recovering");
        err.into_inner()
    });
    state.windows = windows;
    state.windows_at = Some(Instant::now());
}

fn watcher_stopped() {
    let mut state = active_state().lock().unwrap_or_else(|err| {
        tracing::warn!("active window state lock poisoned; recovering");
        err.into_inner()
    });
    state.watcher_pending = false;
    state.bus_info = None;
    state.windows.clear();
    state.windows_at = None;
}

pub(crate) fn send_request(request: &Request) {
    if let Ok(bus) = bus() {
        let _ = bus.request("wm", request);
    }
}
