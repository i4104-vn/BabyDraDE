use crate::domain::lock::LockSession;
use std::sync::{Arc, Mutex, MutexGuard};

pub(super) fn lock_session(session: &Arc<Mutex<LockSession>>) -> MutexGuard<'_, LockSession> {
    session
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
