use crate::domain::island::{ConnectedDevice, NetworkSnapshot, NetworkStatus};

pub trait NetworkReadPort: Send + Sync {
    fn vpn_active(&self) -> bool;
    fn active_network(&self) -> NetworkStatus;
    fn network_snapshot(&self) -> NetworkSnapshot;
    fn network_speed(&self) -> (f32, f32);
    fn airplane_mode_enabled(&self) -> bool;
}

pub trait NetworkCommandPort: Send + Sync {
    fn set_airplane_mode(&self, enabled: bool);
}

pub trait BluetoothReadPort: Send + Sync {
    fn connected_devices(&self) -> Vec<ConnectedDevice>;
    fn bluetooth_enabled(&self) -> bool;
}

pub trait BluetoothCommandPort: Send + Sync {
    fn set_bluetooth_enabled(&self, enabled: bool);
}

pub trait ImeCommandPort: Send + Sync {
    fn set_ime_language(&self, language: &str);
    fn set_ime_method(&self, method: &str);
    fn set_ime_charset(&self, charset: &str);
}
