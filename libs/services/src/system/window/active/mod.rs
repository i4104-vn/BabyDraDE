mod state;
mod watcher;

pub use state::{get_active_window, get_windows};
pub(super) use watcher::send_request;
