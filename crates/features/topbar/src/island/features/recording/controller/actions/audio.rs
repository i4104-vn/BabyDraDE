use crate::island::features::recording::service;
use crate::island::features::recording::ui::RecordingButtonWidget;

/// Toggles audio capture muting and refreshes the mute button's icon, label and alert state.
pub fn toggle_audio_mute_action(button: &RecordingButtonWidget) {
    let muted = service::toggle_recording_audio_mute();
    button.set_icon_and_title(
        if muted {
            "audio-volume-muted"
        } else {
            "audio-volume-high"
        },
        &services::i18n::trans(if muted {
            "recorder.audio_unmute"
        } else {
            "recorder.audio_mute"
        }),
    );
    button.set_alert(muted);
}

/// Toggles microphone muting and refreshes the mute button's icon, label and alert state.
pub fn toggle_mic_mute_action(button: &RecordingButtonWidget) {
    let muted = service::toggle_recording_mic_mute();
    button.set_icon_and_title(
        if muted {
            "microphone-disabled"
        } else {
            "audio-input-microphone"
        },
        &services::i18n::trans(if muted {
            "recorder.mic_unmute"
        } else {
            "recorder.mic_mute"
        }),
    );
    button.set_alert(muted);
}
