use crate::application::ports::RecordingPort;
use crate::domain::island::{RecordingConfig, RecordingState};
use common::enums::RecordingError;
use std::path::PathBuf;

#[derive(Default)]
pub struct SystemRecordingAdapter;

impl RecordingPort for SystemRecordingAdapter {
    fn state(&self) -> RecordingState {
        let mut state = RecordingState::default();
        if self.is_recording() {
            state.status = if self.is_paused() {
                common::enums::RecordingStatus::Paused
            } else {
                common::enums::RecordingStatus::Recording
            };
            state.elapsed_secs = self.elapsed_secs();
            state.is_audio_muted = false;
            state.is_mic_muted = false;
        }
        state
    }

    fn is_recording(&self) -> bool {
        false
    }

    fn is_paused(&self) -> bool {
        false
    }

    fn elapsed_secs(&self) -> u64 {
        0
    }

    fn recordings_directory(&self) -> PathBuf {
        dirs::video_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(std::env::temp_dir)
    }

    fn select_geometry(&self) -> Option<String> {
        services::system::display::select_screen_geometry()
    }

    fn display_output_names(&self) -> Vec<String> {
        services::system::display::display_output_names()
    }

    fn start(&self, _config: &RecordingConfig) -> Result<(), RecordingError> {
        Err(RecordingError::Unavailable)
    }

    fn stop(&self) -> Result<(), RecordingError> {
        Err(RecordingError::Unavailable)
    }

    fn toggle_pause(&self) -> Result<(), RecordingError> {
        Err(RecordingError::Unavailable)
    }

    fn toggle_audio_mute(&self) -> bool {
        false
    }

    fn toggle_mic_mute(&self) -> bool {
        false
    }
}
