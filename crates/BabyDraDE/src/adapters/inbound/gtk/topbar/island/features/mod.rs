pub mod clipboard;
pub mod default;
pub mod media;
pub mod power;
pub mod recording;
pub mod system;
pub mod welcome;
pub use crate::adapters::inbound::gtk::topbar::island::engine::IslandFeature;
pub use clipboard::ClipboardFeature;
pub use default::DefaultFeature;
pub use media::MediaFeature;
pub use power::PowerFeature;
pub use recording::RecordingFeature;
pub use system::{
    BatteryFeature, BluetoothFeature, BrightnessFeature, ImeFeature, NetworkFeature, VolumeFeature,
};
pub use welcome::WelcomeFeature;
