use super::watcher::{ensure_active_watcher, send_request};
use crate::protocol::Request;
use crate::system::window::ActiveWindowInfo;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const WINDOWS_REFRESH_INTERVAL: Duration = Duration::from_secs(2);

pub(super) struct ActiveState {
    pub(super) bus_info: Option<ActiveWindowInfo>,
    pub(super) watcher_pending: bool,
    pub(super) watcher_at: Option<Instant>,
    pub(super) windows: Vec<ActiveWindowInfo>,
    pub(super) windows_at: Option<Instant>,
}

impl ActiveState {
    fn new() -> Self {
        Self {
            bus_info: None,
            watcher_pending: false,
            watcher_at: None,
            windows: Vec::new(),
            windows_at: None,
        }
    }
}

pub(super) fn active_state() -> &'static Mutex<ActiveState> {
    static ACTIVE: OnceLock<Mutex<ActiveState>> = OnceLock::new();
    ACTIVE.get_or_init(|| Mutex::new(ActiveState::new()))
}

pub fn get_active_window() -> Option<ActiveWindowInfo> {
    let now = Instant::now();
    let mut state = active_state().lock().unwrap_or_else(|err| {
        tracing::warn!("active window state lock poisoned; recovering");
        err.into_inner()
    });
    ensure_active_watcher(&mut state, now);
    state.bus_info.clone()
}

pub fn get_windows() -> Vec<ActiveWindowInfo> {
    let now = Instant::now();
    let mut state = active_state().lock().unwrap_or_else(|err| {
        tracing::warn!("active window state lock poisoned; recovering");
        err.into_inner()
    });
    ensure_active_watcher(&mut state, now);
    let refreshed = state
        .windows_at
        .is_some_and(|at| now.saturating_duration_since(at) < WINDOWS_REFRESH_INTERVAL);
    if !refreshed {
        state.windows_at = Some(now);
        drop(state);
        send_request(&Request::WindowList);
        let state = active_state().lock().unwrap_or_else(|err| err.into_inner());
        return state.windows.clone();
    }
    state.windows.clone()
}
