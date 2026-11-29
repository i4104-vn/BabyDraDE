mod probe;
mod state;
mod watcher;

#[cfg(test)]
pub(crate) use probe::parse_wlrctl_line;
#[cfg(test)]
pub(crate) use state::fallback_probe_due;
pub use state::get_active_window;
pub(super) use watcher::send_request;
