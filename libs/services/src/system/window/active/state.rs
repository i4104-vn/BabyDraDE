use super::watcher::ensure_active_watcher;
use crate::system::window::ActiveWindowInfo;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

pub(super) struct ActiveState {
    pub(super) bus_info: Option<ActiveWindowInfo>,
    pub(super) watcher_pending: bool,
    pub(super) watcher_at: Option<Instant>,
}

impl ActiveState {
    fn new() -> Self {
        Self {
            bus_info: None,
            watcher_pending: false,
            watcher_at: None,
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
