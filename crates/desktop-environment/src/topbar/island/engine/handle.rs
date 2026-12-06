use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static REQUEST_SEQ: AtomicU64 = AtomicU64::new(0);

pub(crate) fn current_seq() -> u64 {
    REQUEST_SEQ.load(Ordering::Relaxed)
}

/// Per-view queue entry. A request keeps its `request_seq` while queued so equal
/// priorities are shown oldest-first. The timeout only starts once the view is
/// actually displayed; a preempted view keeps its remaining time for later.
#[derive(Default)]
pub(crate) struct ViewState {
    pub(crate) requested: Cell<bool>,
    pub(crate) displayed: Cell<bool>,
    pub(crate) request_seq: Cell<u64>,
    duration: Cell<Option<Duration>>,
    remaining: Cell<Option<Duration>>,
    deadline: Cell<Option<Instant>>,
}

impl ViewState {
    fn next_seq() -> u64 {
        REQUEST_SEQ.fetch_add(1, Ordering::Relaxed)
    }

    pub(crate) fn request(&self) {
        if !self.requested.get() {
            self.requested.set(true);
            self.request_seq.set(Self::next_seq());
        }
    }

    /// Keeps the view visible until it is explicitly hidden.
    pub(crate) fn show(&self) {
        self.request();
        self.duration.set(None);
        self.remaining.set(None);
        self.deadline.set(None);
    }

    pub(crate) fn show_for(&self, duration: Duration) {
        self.request();
        self.duration.set(Some(duration));
        if self.displayed.get() {
            self.deadline.set(Some(Instant::now() + duration));
            self.remaining.set(None);
        } else {
            self.remaining.set(Some(duration));
            self.deadline.set(None);
        }
    }

    pub(crate) fn hide(&self) {
        self.requested.set(false);
        self.duration.set(None);
        self.remaining.set(None);
        self.deadline.set(None);
    }

    pub(crate) fn begin_display(&self, now: Instant) {
        self.displayed.set(true);
        let Some(duration) = self.duration.get() else {
            self.deadline.set(None);
            return;
        };
        let remaining = self.remaining.get().unwrap_or(duration);
        self.remaining.set(None);
        self.deadline.set(Some(now + remaining));
    }

    pub(crate) fn end_display(&self, now: Instant) {
        if let Some(deadline) = self.deadline.get() {
            self.remaining
                .set(Some(deadline.saturating_duration_since(now)));
        }
        self.deadline.set(None);
        self.displayed.set(false);
    }

    pub(crate) fn expire_if_due(&self, now: Instant) {
        if self.displayed.get() && self.deadline.get().is_some_and(|deadline| now >= deadline) {
            self.hide();
        }
    }
}

#[derive(Clone)]
pub struct IslandViewHandle {
    pub(crate) state: Rc<ViewState>,
}

impl IslandViewHandle {
    pub fn show(&self) {
        self.state.show();
    }

    pub fn show_for(&self, duration: Duration) {
        self.state.show_for(duration);
    }

    pub fn hide(&self) {
        self.state.hide();
    }

    pub fn override_show(&self) {
        self.state.show();
    }

    pub fn override_show_for(&self, duration: Duration) {
        self.state.show_for(duration);
    }

    pub fn release_override(&self) {
        self.state.hide();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_timeout_starts_when_shown() {
        let state = ViewState::default();
        let now = Instant::now();

        state.show_for(Duration::from_secs(2));
        assert!(state.requested.get());
        assert!(state.deadline.get().is_none());

        state.begin_display(now);
        assert_eq!(state.deadline.get(), Some(now + Duration::from_secs(2)));

        state.expire_if_due(now + Duration::from_secs(1));
        assert!(state.requested.get());

        state.expire_if_due(now + Duration::from_secs(2));
        assert!(!state.requested.get());
    }

    #[test]
    fn queued_request_does_not_expire_before_display() {
        let state = ViewState::default();
        let now = Instant::now();

        state.show_for(Duration::from_secs(2));
        state.expire_if_due(now + Duration::from_secs(10));
        assert!(state.requested.get());

        state.begin_display(now + Duration::from_secs(10));
        assert_eq!(state.deadline.get(), Some(now + Duration::from_secs(12)));
    }

    #[test]
    fn preemption_preserves_remaining_time() {
        let state = ViewState::default();
        let now = Instant::now();

        state.show_for(Duration::from_secs(4));
        state.begin_display(now);
        state.end_display(now + Duration::from_secs(1));
        assert_eq!(state.remaining.get(), Some(Duration::from_secs(3)));

        state.begin_display(now + Duration::from_secs(10));
        assert_eq!(state.deadline.get(), Some(now + Duration::from_secs(13)));
    }

    #[test]
    fn persistent_show_clears_timeout() {
        let state = ViewState::default();

        state.show_for(Duration::from_secs(4));
        state.show();

        assert!(state.requested.get());
        assert!(state.duration.get().is_none());
        assert!(state.deadline.get().is_none());
    }

    #[test]
    fn hide_clears_queue_entry() {
        let state = ViewState::default();

        state.show_for(Duration::from_secs(4));
        state.hide();

        assert!(!state.requested.get());
        assert!(state.remaining.get().is_none());
        assert!(state.deadline.get().is_none());
    }
}
