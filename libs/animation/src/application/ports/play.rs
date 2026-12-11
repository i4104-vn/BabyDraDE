use crate::domain::Cancel;

pub type PendingCallback = Box<dyn FnOnce()>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnimationHandle(pub(in crate::application) u64);

impl AnimationHandle {
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

pub struct PlayOptions {
    pub(in crate::application) on_complete: Option<PendingCallback>,
    pub(in crate::application) on_cancel: Option<PendingCallback>,
    pub(in crate::application) cancel: Option<Box<dyn Cancel>>,
}

impl PlayOptions {
    #[must_use]
    pub fn new() -> Self {
        Self {
            on_complete: None,
            on_cancel: None,
            cancel: None,
        }
    }

    #[must_use]
    pub fn on_complete(mut self, callback: impl FnOnce() + 'static) -> Self {
        self.on_complete = Some(Box::new(callback));
        self
    }

    #[must_use]
    pub fn on_cancel(mut self, callback: impl FnOnce() + 'static) -> Self {
        self.on_cancel = Some(Box::new(callback));
        self
    }

    #[must_use]
    pub fn cancel(mut self, cancellation: impl Cancel + 'static) -> Self {
        self.cancel = Some(Box::new(cancellation));
        self
    }
}

impl Default for PlayOptions {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}
