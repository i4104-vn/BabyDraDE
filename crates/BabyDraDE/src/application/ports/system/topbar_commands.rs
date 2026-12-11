use crate::application::ports::topbar::{
    AppMenuCommandPort, AudioCommandPort, BluetoothCommandPort, BrightnessCommandPort,
    ClipboardCommandPort, ImeCommandPort, MediaCommandPort, NightLightCommandPort,
    SettingsCommandPort, TrayCommandPort, WindowCommandPort,
};

pub trait TopbarCommandPort:
    AudioCommandPort
    + BrightnessCommandPort
    + NightLightCommandPort
    + BluetoothCommandPort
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
