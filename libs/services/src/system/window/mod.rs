use std::time::{Duration, Instant};
mod actions;
mod active;
mod identity;
mod usage;

#[cfg(test)]
mod tests;
pub use actions::{
    close_window_by_app, maximize_active_window, minimize_active_window, send_window_action,
    toggle_fullscreen_active_window,
};
pub use active::get_active_window;
pub use common::protocol::ActiveWindowInfo;
pub use identity::{
    get_app_display_name, get_app_display_name_with_pid, get_process_app_name, get_title_app_part,
    get_window_app_candidates, get_window_desktop_entry_id, get_window_icon_id, is_shared_app_id,
};
pub use usage::{process_usage, ProcessUsageInfo};

pub(crate) fn refresh_due(last: Option<Instant>, now: Instant, interval: Duration) -> bool {
    last.is_none_or(|at| now.saturating_duration_since(at) >= interval)
}
