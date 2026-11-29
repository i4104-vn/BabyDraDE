
use super::recording::{
    is_recording_audio_muted, is_recording_mic_muted, toggle_recording_audio_mute,
    toggle_recording_mic_mute,
};

pub fn toggle_audio_mute() -> bool {
    toggle_recording_audio_mute()
}

pub fn toggle_mic_mute() -> bool {
    toggle_recording_mic_mute()
}

pub fn is_audio_muted() -> bool {
    is_recording_audio_muted()
}

pub fn is_mic_muted() -> bool {
    is_recording_mic_muted()
}
