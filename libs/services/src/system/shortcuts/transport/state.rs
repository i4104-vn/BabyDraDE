
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use common::protocol::Incoming;

use crate::protocol::Bus;
use crate::system::shortcuts::error::ShortcutError;

use super::error::io_error;

pub(crate) const WM_PEER: &str = "wm";
pub(super) const REPLY_TIMEOUT: Duration = Duration::from_secs(2);

static NEXT_PEER: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
pub(crate) struct ClientState {
    pub(crate) bus: Option<Arc<Bus>>,
    pub(crate) deferred: VecDeque<Incoming>,
}

pub(crate) fn lock_state(state: &Mutex<ClientState>) -> MutexGuard<'_, ClientState> {
    state.lock().unwrap_or_else(|err| {
        tracing::warn!("shortcut client state lock poisoned; recovering");
        err.into_inner()
    })
}

pub(crate) fn valid_owner(owner: &str) -> bool {
    !owner.trim().is_empty()
}

pub(crate) fn connect_bus() -> Result<Bus, ShortcutError> {
    let serial = NEXT_PEER.fetch_add(1, Ordering::Relaxed);
    let name = format!("shortcuts.{}.{}", std::process::id(), serial);
    Bus::connect(&name).map_err(io_error)
}

pub(crate) fn ensure_bus(state: &mut ClientState) -> Result<Arc<Bus>, ShortcutError> {
    if state.bus.is_none() {
        state.bus = Some(Arc::new(connect_bus()?));
    }
    state
        .bus
        .clone()
        .ok_or_else(|| ShortcutError::Failed("shortcut bus is unavailable".to_string()))
}
