pub use common::enums::{RecordingArea, RecordingMode, RecordingStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingConfig {
    pub mode: RecordingMode,
    pub resolution: Option<(u32, u32)>,
    pub framerate: u32,
    pub format: String,
    pub hdr: bool,
    pub audio: bool,
    pub audio_device: Option<String>,
    pub codec: Option<String>,
}

impl Default for RecordingConfig {
    fn default() -> Self {
        Self {
            mode: RecordingMode::Fullscreen,
            resolution: None,
            framerate: 60,
            format: "mp4".to_string(),
            hdr: false,
            audio: false,
            audio_device: None,
            codec: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordingState {
    pub status: RecordingStatus,
    pub elapsed_secs: u64,
    pub mode_name: String,
    pub format: String,
    pub framerate: u32,
    pub hdr: bool,
    pub audio_enabled: bool,
    pub is_audio_muted: bool,
    pub is_mic_muted: bool,
}

impl RecordingState {
    #[must_use]
    pub fn is_recording(&self) -> bool {
        !matches!(self.status, RecordingStatus::Idle)
    }

    #[must_use]
    pub fn is_paused(&self) -> bool {
        matches!(self.status, RecordingStatus::Paused)
    }
}
