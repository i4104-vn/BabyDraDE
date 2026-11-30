use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

pub use crate::island::features::recording::models::IslandRecordingState;
use crate::island::poller::spawn_cached_poller;

use super::recording;

fn read_recording_state() -> IslandRecordingState {
    let mut state = IslandRecordingState::default();

    if recording::is_recording() {
        state.is_recording = true;
        state.is_paused = recording::is_paused();
        state.elapsed_secs = recording::get_elapsed_secs();
        state.is_audio_muted = recording::is_recording_audio_muted();
        state.is_mic_muted = recording::is_recording_mic_muted();
    }

    state
}

/// Polls recorder state on a background thread and caches the latest snapshot for the UI.
pub fn spawn_recording_polling() -> Rc<RefCell<IslandRecordingState>> {
    spawn_cached_poller(
        "island-recorder-poll",
        Duration::from_millis(500),
        IslandRecordingState::default(),
        read_recording_state,
    )
}
