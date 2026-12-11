use crate::domain::island::{RecordingConfig, RecordingState};
use common::enums::RecordingError;
use std::path::PathBuf;

pub trait RecordingPort: Send + Sync {
    fn state(&self) -> RecordingState;
    fn is_recording(&self) -> bool;
    fn is_paused(&self) -> bool;
    fn elapsed_secs(&self) -> u64;
    fn recordings_directory(&self) -> PathBuf;
    fn select_geometry(&self) -> Option<String>;
    fn display_output_names(&self) -> Vec<String>;
    fn start(&self, config: &RecordingConfig) -> Result<(), RecordingError>;
    fn stop(&self) -> Result<(), RecordingError>;
    fn toggle_pause(&self) -> Result<(), RecordingError>;
    fn toggle_audio_mute(&self) -> bool;
    fn toggle_mic_mute(&self) -> bool;
}
