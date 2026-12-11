use crate::application::ports::topbar::{
    AudioReadPort, BatteryReadPort, BluetoothReadPort, BrightnessReadPort, ClipboardReadPort,
    MediaReadPort, MetricsReadPort, NetworkReadPort, NightLightReadPort, TrayReadPort,
    WindowReadPort,
};

pub trait TopbarReadPort:
    AudioReadPort
    + BrightnessReadPort
    + NightLightReadPort
    + NetworkReadPort
    + BluetoothReadPort
    + MediaReadPort
    + ClipboardReadPort
    + MetricsReadPort
    + BatteryReadPort
    + TrayReadPort
    + WindowReadPort
    + Send
    + Sync
{
}

impl<T> TopbarReadPort for T where
    T: AudioReadPort
        + BrightnessReadPort
        + NightLightReadPort
        + NetworkReadPort
        + BluetoothReadPort
        + MediaReadPort
        + ClipboardReadPort
        + MetricsReadPort
        + BatteryReadPort
        + TrayReadPort
        + WindowReadPort
        + Send
        + Sync
{
}
