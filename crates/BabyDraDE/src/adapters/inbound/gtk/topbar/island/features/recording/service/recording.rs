use crate::adapters::inbound::gtk::topbar::island::features::recording::models::RecordingConfig;
use std::path::PathBuf;

pub fn is_recording() -> bool {
    false
}

pub fn is_paused() -> bool {
    false
}

pub fn get_elapsed_secs() -> u64 {
    0
}

pub fn get_recordings_dir() -> PathBuf {
    dirs::video_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
}

pub fn select_geometry_str_with_slurp() -> Option<String> {
    let output = std::process::Command::new("slurp").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let geometry = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!geometry.is_empty()).then_some(geometry)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordingError;

pub fn start_recording(_config: &RecordingConfig) -> Result<(), RecordingError> {
    Err(RecordingError)
}

pub fn stop_recording() -> Result<(), RecordingError> {
    Err(RecordingError)
}

pub fn toggle_pause() -> Result<(), RecordingError> {
    Err(RecordingError)
}

pub fn is_recording_audio_muted() -> bool {
    false
}

pub fn is_recording_mic_muted() -> bool {
    false
}

pub fn toggle_recording_audio_mute() -> bool {
    false
}

pub fn toggle_recording_mic_mute() -> bool {
    false
}
