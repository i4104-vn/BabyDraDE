use crate::application::ports::RecordingPort;
use crate::domain::island::RecordingState;
use common::constants::island::RECORDING_POLL_INTERVAL;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use crate::adapters::inbound::topbar::island::services::poller::spawn_cached_poller;

pub fn spawn_recording_polling(recording: Arc<dyn RecordingPort>) -> Rc<RefCell<RecordingState>> {
    spawn_cached_poller(
        "island-recorder-poll",
        RECORDING_POLL_INTERVAL,
        RecordingState::default(),
        move || recording.state(),
    )
}
