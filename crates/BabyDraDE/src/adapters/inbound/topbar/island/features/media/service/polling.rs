use crate::adapters::inbound::topbar::island::services::poller::spawn_cached_poller;
use crate::application::ports::TopbarReadPort;
use common::constants::island::MEDIA_POLL_INTERVAL;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub fn spawn_playerctl_polling(reader: Arc<dyn TopbarReadPort>) -> Rc<RefCell<Option<String>>> {
    spawn_cached_poller(
        "island-playerctl-poll",
        MEDIA_POLL_INTERVAL,
        None,
        move || reader.media_metadata(),
    )
}
