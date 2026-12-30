use super::core::{send_wm_request, SystemTopbarAdapter};
use crate::adapters::outbound::system::{bluetooth, network};
use crate::application::ports::{
    BluetoothCommandPort, BluetoothReadPort, ImeCommandPort, NetworkReadPort,
    NightLightCommandPort, NightLightReadPort,
};
use crate::domain::island::{ConnectedDevice, NetworkSnapshot, NetworkStatus};
use common::protocol::Request;
use services::system::{display, is_vpn_active};

impl NetworkReadPort for SystemTopbarAdapter {
    fn vpn_active(&self) -> bool {
        is_vpn_active()
    }

    fn active_network(&self) -> NetworkStatus {
        network::status()
    }

    fn network_snapshot(&self) -> NetworkSnapshot {
        network::snapshot()
    }

    fn network_speed(&self) -> (f32, f32) {
        let snapshot = self
            .network_reader
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .read();
        (snapshot.rx_speed_bps, snapshot.tx_speed_bps)
    }
}

impl BluetoothReadPort for SystemTopbarAdapter {
    fn connected_devices(&self) -> Vec<ConnectedDevice> {
        bluetooth::connected_devices()
    }

    fn bluetooth_enabled(&self) -> bool {
        bluetooth::enabled()
    }
}

impl BluetoothCommandPort for SystemTopbarAdapter {
    fn set_bluetooth_enabled(&self, enabled: bool) {
        let state = if enabled {
            common::enums::BluetoothPowerState::Enabled
        } else {
            common::enums::BluetoothPowerState::Disabled
        };
        bluetooth::set_enabled(state);
    }
}

impl NightLightReadPort for SystemTopbarAdapter {
    fn night_light_active(&self) -> bool {
        display::is_night_light_active()
    }
}

impl NightLightCommandPort for SystemTopbarAdapter {
    fn set_night_light_active(&self, enabled: bool) {
        let state = if enabled {
            common::enums::NightLightState::Enabled
        } else {
            common::enums::NightLightState::Disabled
        };
        display::set_night_light(state);
    }
}

impl ImeCommandPort for SystemTopbarAdapter {
    fn set_ime_language(&self, language: &str) {
        send_wm_request(&Request::ImeSetLanguage {
            language: language.to_string(),
        });
    }

    fn set_ime_method(&self, method: &str) {
        send_wm_request(&Request::ImeSetMethod {
            method: method.to_string(),
        });
    }

    fn set_ime_charset(&self, charset: &str) {
        send_wm_request(&Request::ImeSetCharset {
            charset: charset.to_string(),
        });
    }
}
