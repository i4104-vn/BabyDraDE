use std::path::PathBuf;

use crate::island::features::recording::models::RecordingConfig;

pub fn is_recording() -> bool {
    false
}

pub fn is_paused() -> bool {
    false
}

pub fn get_elapsed_secs() -> u64 {
    0
}

/// Resolves the recordings directory, falling back to home and then the temp directory.
pub fn get_recordings_dir() -> PathBuf {
    dirs::video_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
}

/// Runs `slurp` and returns the selected geometry.
///
/// # Returns
/// `None` if `slurp` fails or produces no geometry.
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

/// Starts a recording with the supplied settings.
///
/// # Errors
/// Returns `RecordingError` when the recording cannot be started.
pub fn start_recording(_config: &RecordingConfig) -> Result<(), RecordingError> {
    Err(RecordingError)
}

/// Stops the active recording.
///
/// # Errors
/// Returns `RecordingError` when no recording can be stopped.
pub fn stop_recording() -> Result<(), RecordingError> {
    Err(RecordingError)
}

/// Pauses or resumes the active recording.
///
/// # Errors
/// Returns `RecordingError` when no recording can be toggled.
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
