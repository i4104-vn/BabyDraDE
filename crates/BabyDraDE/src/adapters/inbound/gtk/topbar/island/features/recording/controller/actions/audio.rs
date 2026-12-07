use crate::adapters::inbound::gtk::topbar::island::features::recording::service;
use crate::adapters::inbound::gtk::topbar::island::features::recording::ui::RecordingButtonWidget;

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
