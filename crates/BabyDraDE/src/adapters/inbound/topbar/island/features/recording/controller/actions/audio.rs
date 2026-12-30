use crate::adapters::inbound::topbar::island::features::recording::ui::RecordingButtonWidget;
use crate::application::ports::RecordingPort;
use services::i18n::trans;

pub fn toggle_audio_mute_action(button: &RecordingButtonWidget, recording: &dyn RecordingPort) {
    let muted = recording.toggle_audio_mute();
    button.set_icon_and_title(
        if muted {
            "audio-volume-muted"
        } else {
            "audio-volume-high"
        },
        &trans(if muted {
            "recorder.audio_unmute"
        } else {
            "recorder.audio_mute"
        }),
    );
    let alert = if muted {
        common::enums::RecordingAlertState::Alert
    } else {
        common::enums::RecordingAlertState::Normal
    };
    button.set_alert(alert);
}

pub fn toggle_mic_mute_action(button: &RecordingButtonWidget, recording: &dyn RecordingPort) {
    let muted = recording.toggle_mic_mute();
    button.set_icon_and_title(
        if muted {
            "microphone-disabled"
        } else {
            "audio-input-microphone"
        },
        &trans(if muted {
            "recorder.mic_unmute"
        } else {
            "recorder.mic_mute"
        }),
    );
    let alert = if muted {
        common::enums::RecordingAlertState::Alert
    } else {
        common::enums::RecordingAlertState::Normal
    };
    button.set_alert(alert);
}
