use crate::domain::island::ConnectedDevice;
use common::enums::BluetoothPowerState;
use services::system::bluetooth;

pub fn connected_devices() -> Vec<ConnectedDevice> {
    bluetooth::connected_devices_with_timeout()
        .into_iter()
        .map(|(mac, name)| ConnectedDevice::new(mac, name, None))
        .collect()
}

pub fn enabled() -> bool {
    bluetooth::is_enabled_with_timeout()
}

pub fn set_enabled(state: BluetoothPowerState) {
    bluetooth::set_enabled_with_timeout(state);
}
