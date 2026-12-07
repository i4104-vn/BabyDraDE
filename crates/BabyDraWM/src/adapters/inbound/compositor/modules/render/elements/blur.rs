use crate::adapters::inbound::compositor::modules::blur::BlurEngine;
use std::sync::{Arc, Mutex, MutexGuard};

pub(crate) fn blur_engine(lock: &Arc<Mutex<BlurEngine>>) -> MutexGuard<'_, BlurEngine> {
    lock.lock().unwrap_or_else(|poisoned| {
        tracing::warn!("recovering poisoned blur engine lock");
        poisoned.into_inner()
    })
}
