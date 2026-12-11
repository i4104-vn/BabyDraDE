mod state;
mod watcher;

pub use state::get_active_window;
pub(super) use watcher::send_request;
