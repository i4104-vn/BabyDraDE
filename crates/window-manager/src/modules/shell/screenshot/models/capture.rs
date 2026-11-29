
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) struct CaptureState {
    requested: AtomicBool,
}

impl CaptureState {
    pub(crate) const fn new() -> Self {
        Self {
            requested: AtomicBool::new(false),
        }
    }

    pub(crate) fn request(&self) {
        self.requested.store(true, Ordering::SeqCst);
    }

    pub(crate) fn take(&self) -> bool {
        self.requested.swap(false, Ordering::SeqCst)
    }
}
