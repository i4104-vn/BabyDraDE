use crate::application::ports::topbar::{
    AppMenuCommandPort, AudioCommandPort, BluetoothCommandPort, BrightnessCommandPort,
    ClipboardCommandPort, ImeCommandPort, MediaCommandPort, NetworkCommandPort,
    NightLightCommandPort, SettingsCommandPort, TrayCommandPort, WindowCommandPort,
};

pub trait TopbarCommandPort:
    AudioCommandPort
    + BrightnessCommandPort
    + NightLightCommandPort
    + BluetoothCommandPort
    + NetworkCommandPort
    + ImeCommandPort
    + MediaCommandPort
    + ClipboardCommandPort
    + AppMenuCommandPort
    + TrayCommandPort
    + WindowCommandPort
    + SettingsCommandPort
    + Send
    + Sync
{
}

impl<T> TopbarCommandPort for T where
    T: AudioCommandPort
        + BrightnessCommandPort
        + NightLightCommandPort
        + BluetoothCommandPort
        + NetworkCommandPort
        + ImeCommandPort
        + MediaCommandPort
        + ClipboardCommandPort
        + AppMenuCommandPort
        + TrayCommandPort
        + WindowCommandPort
        + SettingsCommandPort
        + Send
        + Sync
{
}
