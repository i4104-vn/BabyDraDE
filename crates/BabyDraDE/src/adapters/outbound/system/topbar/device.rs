use super::core::SystemTopbarAdapter;
use crate::adapters::outbound::system::battery;
use crate::application::ports::{
    AudioCommandPort, AudioReadPort, BatteryReadPort, BrightnessCommandPort, BrightnessReadPort,
};
use crate::domain::island::{BatteryReading, VolumeState};
use services::system::hardware::BacklightReader;
use services::system::volume;
use services::system::volume::get_active_output_name;

impl AudioReadPort for SystemTopbarAdapter {
    fn volume_state(&self) -> VolumeState {
        let (volume, muted) = volume::get_volume_state();
        let mute_state = if muted {
            common::enums::MuteState::Muted
        } else {
            common::enums::MuteState::Unmuted
        };
        VolumeState::new(volume, mute_state)
    }

    fn volume_output_name(&self) -> Option<String> {
        get_active_output_name()
    }
}

impl AudioCommandPort for SystemTopbarAdapter {
    fn set_volume(&self, value: f64) {
        volume::set_volume(value);
    }

    fn set_muted(&self, mute: common::enums::MuteState) {
        volume::set_muted(matches!(mute, common::enums::MuteState::Muted));
    }
}

impl BatteryReadPort for SystemTopbarAdapter {
    fn battery(&self) -> Option<BatteryReading> {
        battery::read()
    }

    fn ac_online(&self) -> bool {
        battery::ac_online()
    }
}

impl BrightnessReadPort for SystemTopbarAdapter {
    fn brightness(&self) -> f64 {
        BacklightReader::new()
            .read()
            .map(|info| f64::from(info.percent))
            .unwrap_or(80.0)
    }
}

impl BrightnessCommandPort for SystemTopbarAdapter {
    fn set_brightness(&self, brightness: f64) {
        let mut reader = BacklightReader::new();
        let _ = reader.set_brightness_percent(brightness.clamp(1.0, 100.0).round() as u8);
    }
}
