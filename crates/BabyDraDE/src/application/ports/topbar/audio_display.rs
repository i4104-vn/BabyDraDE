use crate::domain::island::VolumeState;
use common::enums::{MuteState, NightLightState};

pub trait AudioReadPort: Send + Sync {
    fn volume_state(&self) -> VolumeState;
    fn volume_output_name(&self) -> Option<String>;
}

pub trait AudioCommandPort: Send + Sync {
    fn set_volume(&self, volume: f64);
    fn set_muted(&self, mute: MuteState);
}

pub trait BrightnessReadPort: Send + Sync {
    fn brightness(&self) -> f64;
}

pub trait BrightnessCommandPort: Send + Sync {
    fn set_brightness(&self, brightness: f64);
}

pub trait NightLightReadPort: Send + Sync {
    fn night_light_active(&self) -> bool;
}

pub trait NightLightCommandPort: Send + Sync {
    fn set_night_light_active(&self, state: NightLightState);
}
