use crate::adapters::inbound::gtk::topbar::island::engine::IslandEngine;
use crate::adapters::inbound::gtk::topbar::island::features::{
    clipboard::ClipboardFeature,
    power::PowerFeature,
    recording::RecordingFeature,
    system::{
        BatteryFeature, BluetoothFeature, BrightnessFeature, ImeFeature, NetworkFeature,
        VolumeFeature,
    },
    MediaFeature, WelcomeFeature,
};
use crate::adapters::inbound::gtk::topbar::preload::TopbarPreload;

pub fn register_all(engine: &mut IslandEngine, preload: &TopbarPreload) {
    engine.register_feature(WelcomeFeature::new());
    engine.register_feature(PowerFeature::new());
    engine.register_feature(VolumeFeature::new(preload.volume));
    engine.register_feature(BrightnessFeature::new(preload.brightness));
    engine.register_feature(ImeFeature::new());
    engine.register_feature(NetworkFeature::new(preload.network.clone()));
    engine.register_feature(BluetoothFeature::new(preload.bluetooth.clone()));
    engine.register_feature(BatteryFeature::new(
        preload.island_battery,
        preload.ac_plugged,
    ));
    engine.register_feature(ClipboardFeature::new(
        preload.clipboard_revision,
        preload.clipboard_enabled,
    ));
    engine.register_feature(RecordingFeature::new());
    engine.register_feature(MediaFeature::new());
}
