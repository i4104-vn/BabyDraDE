use crate::adapters::inbound::gtk::topbar::island::features::recording::models::RecordingConfig;
use crate::adapters::inbound::gtk::topbar::island::features::recording::service;

pub fn start_recording_action(config: &RecordingConfig) {
    let _ = service::start_recording(config);
}

pub fn stop_recording_action() {
    let _ = common::threading::spawn_named("babydra-recording-stop", || {
        let _ = service::stop_recording();
    });
}

pub fn toggle_pause_action() {
    let _ = service::toggle_pause();
}
