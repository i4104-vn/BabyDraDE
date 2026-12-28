use crate::application::ports::{BluetoothPort, BtDevice};
use common::enums::BluetoothPowerState;
use services::system::bluetooth;

pub(crate) struct BluetoothAdapter;

impl BluetoothPort for BluetoothAdapter {
    fn enabled(&self) -> bool {
        bluetooth::is_enabled()
    }

    fn set_enabled(&self, enabled: bool) {
        let power = if enabled {
            BluetoothPowerState::Enabled
        } else {
            BluetoothPowerState::Disabled
        };
        bluetooth::set_enabled(power);
    }

    fn devices(&self) -> Vec<BtDevice> {
        bluetooth::devices()
            .into_iter()
            .map(|dev| BtDevice {
                mac: dev.mac,
                name: dev.name,
                connected: dev.connected,
            })
            .collect()
    }

    fn connect(&self, mac: &str) -> bool {
        bluetooth::connect(mac)
    }

    fn disconnect(&self, mac: &str) -> bool {
        bluetooth::disconnect(mac)
    }
}
