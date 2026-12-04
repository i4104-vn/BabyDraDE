use crate::island::features::recording::models::RecordingConfig;
use crate::island::features::recording::service;

/// Requests a recording start with the current configuration.
pub fn start_recording_action(config: &RecordingConfig) {
    let _ = service::start_recording(config);
}

/// Requests a recording stop on a background thread.
pub fn stop_recording_action() {
    std::thread::spawn(|| {
        let _ = service::stop_recording();
    });
}

/// Requests a pause or resume of the active recording.
pub fn toggle_pause_action() {
    let _ = service::toggle_pause();
}
