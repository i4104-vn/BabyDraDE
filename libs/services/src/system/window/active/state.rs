
use std::sync::mpsc::{self, Receiver};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::system::window::ActiveWindowInfo;

use super::probe::{probe_wlrctl, ProbeResult};
use super::watcher::ensure_active_watcher;

const FALLBACK_INTERVAL: Duration = Duration::from_secs(1);
const UNAVAILABLE_BACKOFF: Duration = Duration::from_secs(30);
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) fn throttle_due(last: Option<Instant>, now: Instant, interval: Duration) -> bool {
    last.is_none_or(|started| now.saturating_duration_since(started) >= interval)
}

pub(crate) fn fallback_probe_due(
    watcher_pending: bool,
    probe_pending: bool,
    unavailable: bool,
    last_probe: Option<Instant>,
    now: Instant,
) -> bool {
    !watcher_pending
        && !probe_pending
        && throttle_due(
            last_probe,
            now,
            if unavailable {
                UNAVAILABLE_BACKOFF
            } else {
                FALLBACK_INTERVAL
            },
        )
}

pub(super) struct ActiveState {
    pub(super) bus_info: Option<ActiveWindowInfo>,
    pub(super) watcher_pending: bool,
    fallback: Option<ActiveWindowInfo>,
    probe_at: Option<Instant>,
    probe_pending: bool,
    probe_unavailable: bool,
    probe_results: Receiver<ProbeResult>,
    pub(super) watcher_at: Option<Instant>,
}

impl ActiveState {
    fn new() -> Self {
        let (_tx, rx) = mpsc::channel();
        Self {
            bus_info: None,
            watcher_pending: false,
            fallback: None,
            probe_at: None,
            probe_pending: false,
            probe_unavailable: false,
            probe_results: rx,
            watcher_at: None,
        }
    }
}

pub(super) fn active_state() -> &'static Mutex<ActiveState> {
    static ACTIVE: OnceLock<Mutex<ActiveState>> = OnceLock::new();
    ACTIVE.get_or_init(|| Mutex::new(ActiveState::new()))
}

fn collect_probe_result(state: &mut ActiveState, now: Instant) {
    if !state.probe_pending {
        return;
    }
    match state.probe_results.try_recv() {
        Ok(ProbeResult::Snapshot(info)) => {
            state.probe_pending = false;
            state.probe_unavailable = false;
            if state.bus_info.is_none() {
                state.fallback = info;
            }
        }
        Ok(ProbeResult::Unavailable) => {
            state.probe_pending = false;
            state.probe_unavailable = true;
        }
        Err(mpsc::TryRecvError::Disconnected) => state.probe_pending = false,
        Err(mpsc::TryRecvError::Empty) => {
            if state
                .probe_at
                .is_some_and(|at| now.saturating_duration_since(at) >= PROBE_TIMEOUT)
            {
                state.probe_pending = false;
            }
        }
    }
}

fn start_probe(state: &mut ActiveState, now: Instant) {
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("babydra-wlrctl-active".into())
        .spawn(move || {
            let result = match probe_wlrctl() {
                Ok(info) => ProbeResult::Snapshot(info),
                Err(_) => ProbeResult::Unavailable,
            };
            let _ = tx.send(result);
        });
    if spawned.is_ok() {
        state.probe_results = rx;
        state.probe_pending = true;
        state.probe_at = Some(now);
    } else {
        state.probe_at = None;
    }
}

pub fn get_active_window() -> Option<ActiveWindowInfo> {
    let now = Instant::now();
    let mut state = active_state().lock().unwrap_or_else(|err| {
        tracing::warn!("active window state lock poisoned; recovering");
        err.into_inner()
    });
    collect_probe_result(&mut state, now);
    ensure_active_watcher(&mut state, now);

    if let Some(info) = state.bus_info.as_ref() {
        return Some(info.clone());
    }
    if fallback_probe_due(
        state.watcher_pending,
        state.probe_pending,
        state.probe_unavailable,
        state.probe_at,
        now,
    ) {
        start_probe(&mut state, now);
    }
    state.fallback.clone()
}
