
use crate::island::features::recording::models::RecordingConfig;
use crate::island::features::recording::service;

pub fn start_recording_action(config: &RecordingConfig) {
    let _ = service::start_recording(config);
}

pub fn stop_recording_action() {
    std::thread::spawn(|| {
        let _ = service::stop_recording();
    });
}

pub fn toggle_pause_action() {
    let _ = service::toggle_pause();
}
