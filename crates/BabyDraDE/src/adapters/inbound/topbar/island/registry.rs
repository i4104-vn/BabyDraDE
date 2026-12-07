use crate::adapters::inbound::topbar::island::engine::IslandEngine;
use crate::adapters::inbound::topbar::island::features::{
    clipboard::ClipboardFeature,
    power::PowerFeature,
    recording::RecordingFeature,
    system::{
        BatteryFeature, BluetoothFeature, BrightnessFeature, ImeFeature, NetworkFeature,
        VolumeFeature,
    },
    MediaFeature, WelcomeFeature,
};
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{DesktopPort, RecordingPort, TopbarCommandPort, TopbarReadPort};
use crate::application::queries::TopbarPreload;
use std::sync::Arc;

pub fn register_all(
    engine: &mut IslandEngine,
    preload: &TopbarPreload,
    power_action: Arc<ExecutePowerActionHandler>,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
    desktop: Arc<dyn DesktopPort>,
    recording: Arc<dyn RecordingPort>,
) {
    engine.register_feature(WelcomeFeature::new());
    engine.register_feature(PowerFeature::new(power_action));
    engine.register_feature(VolumeFeature::new(preload.volume, reader.clone()));
    engine.register_feature(BrightnessFeature::new(preload.brightness, reader.clone()));
    engine.register_feature(ImeFeature::new());
    engine.register_feature(NetworkFeature::new(preload.network.clone(), reader.clone()));
    engine.register_feature(BluetoothFeature::new(
        preload.bluetooth.clone(),
        reader.clone(),
    ));
    engine.register_feature(BatteryFeature::new(
        preload.battery.clone(),
        preload.ac_plugged,
        reader.clone(),
    ));
    engine.register_feature(ClipboardFeature::new(
        preload.clipboard_revision,
        preload.clipboard_enabled,
        reader.clone(),
        commands.clone(),
    ));
    engine.register_feature(RecordingFeature::new(recording, desktop));
    engine.register_feature(MediaFeature::new(reader, commands));
}
