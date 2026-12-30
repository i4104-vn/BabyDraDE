use crate::application::ports::{
    CaCertificate, CertificatePort, SystemPorts, VpnConnection, VpnPort, WifiNetwork, WifiPort,
};
use common::enums::{VpnConnectionState, WifiPowerState};
use std::path::Path;
use std::sync::Arc;

pub(crate) struct SystemAdapter;

impl WifiPort for SystemAdapter {
    fn enabled(&self) -> bool {
        services::system::wifi::get_wifi_enabled()
    }

    fn set_enabled(&self, power: WifiPowerState) -> Result<(), String> {
        services::system::wifi::set_wifi_enabled(matches!(power, WifiPowerState::Enabled))
    }

    fn scan(&self) -> Vec<WifiNetwork> {
        services::system::wifi::scan_wifi_networks()
            .into_iter()
            .map(|network| WifiNetwork {
                ssid: network.ssid,
                signal: network.signal,
                security: network.security,
                active: network.active,
                saved: network.saved,
            })
            .collect()
    }

    fn connect(&self, ssid: &str, password: Option<&str>) -> Result<(), String> {
        services::system::wifi::connect_wifi(ssid, password)
    }

    fn disconnect(&self, ssid: &str) -> Result<(), String> {
        services::system::wifi::disconnect_wifi(ssid)
    }

    fn forget(&self, ssid: &str) -> Result<(), String> {
        services::system::wifi::forget_wifi(ssid)
    }
}

impl VpnPort for SystemAdapter {
    fn list(&self) -> Vec<VpnConnection> {
        services::system::vpn::list_vpn_connections()
            .into_iter()
            .map(|connection| VpnConnection {
                name: connection.name,
                uuid: connection.uuid,
                vpn_type: connection.vpn_type,
                active: connection.active,
            })
            .collect()
    }

    fn import(&self, path: &Path) -> Result<(), String> {
        services::system::vpn::import_vpn_profile(path)
    }

    fn delete(&self, uuid: &str) -> Result<(), String> {
        services::system::vpn::delete_vpn(uuid)
    }

    fn set_active(&self, uuid: &str, state: VpnConnectionState) -> Result<(), String> {
        services::system::vpn::set_vpn_active(uuid, matches!(state, VpnConnectionState::Active))
    }
}

impl CertificatePort for SystemAdapter {
    fn list(&self) -> Vec<CaCertificate> {
        services::system::certificates::list_ca_certificates()
            .into_iter()
            .map(|certificate| CaCertificate {
                name: certificate.name,
                path: certificate.path,
                trusted: certificate.trusted,
            })
            .collect()
    }

    fn install(&self, src: &Path) -> Result<(), String> {
        services::system::certificates::install_ca_certificate(src)
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        services::system::certificates::remove_ca_certificate(path)
    }
}

pub(crate) fn system_ports() -> SystemPorts {
    let adapter: Arc<SystemAdapter> = Arc::new(SystemAdapter);
    SystemPorts::new(
        adapter.clone(),
        Arc::new(super::bluetooth::BluetoothAdapter),
        adapter.clone(),
        adapter,
        Arc::new(super::monitors::DisplayAdapter),
    )
}
