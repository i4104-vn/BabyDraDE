use crate::adapters::inbound::topbar::island::features::recording::models::RecordingConfig;
use crate::application::ports::RecordingPort;
use common::threading;
use std::sync::Arc;

pub fn start_recording_action(config: &RecordingConfig, recording: &dyn RecordingPort) {
    let _ = recording.start(config);
}

pub fn stop_recording_action(recording: Arc<dyn RecordingPort>) {
    let _ = threading::spawn_named("babydra-recording-stop", move || {
        let _ = recording.stop();
    });
}

pub fn toggle_pause_action(recording: &dyn RecordingPort) {
    let _ = recording.toggle_pause();
}
