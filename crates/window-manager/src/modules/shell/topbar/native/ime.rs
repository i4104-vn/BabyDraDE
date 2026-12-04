use std::time::{Duration, Instant};

use crate::modules::shell::topbar::island::features::system::ime::service::ImeSnapshot;

use super::state::TopbarOverlay;

const POLL_INTERVAL: Duration = Duration::from_millis(100);
const NOTICE_DURATION: Duration = Duration::from_secs(2);

pub(super) fn poll(overlay: &mut TopbarOverlay) {
    let now = Instant::now();
    if overlay
        .ime_last_poll
        .is_some_and(|last_poll| last_poll.elapsed() < POLL_INTERVAL)
    {
        return;
    }
    overlay.ime_last_poll = Some(now);

    crate::modules::shell::topbar::bridge::drain();
    for event in crate::modules::shell::topbar::bridge::poll_ime_events() {
        let Some(snapshot) = ImeSnapshot::from_event(&event) else {
            continue;
        };
        if let Some(previous) = overlay.ime_state.as_ref() {
            if previous != &snapshot {
                overlay.ime_notice = Some((snapshot.title(previous), Instant::now()));
            }
        }
        overlay.ime_state = Some(snapshot);
    }

    if overlay
        .ime_notice
        .as_ref()
        .is_some_and(|(_, shown_at)| shown_at.elapsed() >= NOTICE_DURATION)
    {
        overlay.ime_notice = None;
    }
}
