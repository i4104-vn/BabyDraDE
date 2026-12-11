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
            state.is_recording = true;
            state.is_paused = self.is_paused();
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
        let output = std::process::Command::new("slurp").output().ok()?;
        if !output.status.success() {
            return None;
        }
        let geometry = String::from_utf8_lossy(&output.stdout).trim().to_string();
        (!geometry.is_empty()).then_some(geometry)
    }

    fn display_output_names(&self) -> Vec<String> {
        let names: Vec<String> = std::process::Command::new("xrandr")
            .arg("--query")
            .output()
            .map(|output| {
                String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .filter(|line| line.contains(" connected"))
                    .filter_map(|line| line.split_whitespace().next().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();

        if names.is_empty() {
            vec!["Display 1".to_string()]
        } else {
            names
        }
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
