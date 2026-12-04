use crate::modules::shell::topbar::island::engine::IslandEngine;
use crate::modules::shell::topbar::island::features::{
    clipboard::ClipboardFeature,
    power::PowerFeature,
    recording::RecordingFeature,
    system::{
        BatteryFeature, BluetoothFeature, BrightnessFeature, ImeFeature, NetworkFeature,
        VolumeFeature,
    },
    MediaFeature, WelcomeFeature,
};

pub fn register_all(engine: &mut IslandEngine) {
    engine.register_feature(WelcomeFeature::new());
    engine.register_feature(PowerFeature::new());
    engine.register_feature(VolumeFeature::new());
    engine.register_feature(BrightnessFeature::new());
    engine.register_feature(ImeFeature::new());
    engine.register_feature(NetworkFeature::new());
    engine.register_feature(BluetoothFeature::new());
    engine.register_feature(BatteryFeature::new());
    engine.register_feature(ClipboardFeature::new());
    engine.register_feature(RecordingFeature::new());
    engine.register_feature(MediaFeature::new());
}
