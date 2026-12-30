use common::enums::{BluetoothPowerState, VpnConnectionState, WifiPowerState};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WifiNetwork {
    pub(crate) ssid: String,
    pub(crate) signal: u8,
    pub(crate) security: String,
    pub(crate) active: bool,
    pub(crate) saved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BtDevice {
    pub(crate) mac: String,
    pub(crate) name: String,
    pub(crate) connected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VpnConnection {
    pub(crate) name: String,
    pub(crate) uuid: String,
    pub(crate) vpn_type: String,
    pub(crate) active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CaCertificate {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) trusted: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MonitorInfo {
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) refresh_rate: f64,
    pub(crate) orientation: String,
    pub(crate) available_resolutions: Vec<String>,
    pub(crate) available_rates: Vec<f64>,
}

pub(crate) trait WifiPort: Send + Sync {
    fn enabled(&self) -> bool;
    fn set_enabled(&self, power: WifiPowerState) -> Result<(), String>;
    fn scan(&self) -> Vec<WifiNetwork>;
    fn connect(&self, ssid: &str, password: Option<&str>) -> Result<(), String>;
    fn disconnect(&self, ssid: &str) -> Result<(), String>;
    fn forget(&self, ssid: &str) -> Result<(), String>;
}

pub(crate) trait BluetoothPort: Send + Sync {
    fn enabled(&self) -> bool;
    fn set_enabled(&self, power: BluetoothPowerState);
    fn devices(&self) -> Vec<BtDevice>;
    fn connect(&self, mac: &str) -> bool;
    fn disconnect(&self, mac: &str) -> bool;
}

pub(crate) trait VpnPort: Send + Sync {
    fn list(&self) -> Vec<VpnConnection>;
    fn import(&self, path: &Path) -> Result<(), String>;
    fn delete(&self, uuid: &str) -> Result<(), String>;
    fn set_active(&self, uuid: &str, state: VpnConnectionState) -> Result<(), String>;
}

pub(crate) trait CertificatePort: Send + Sync {
    fn list(&self) -> Vec<CaCertificate>;
    fn install(&self, src: &Path) -> Result<(), String>;
    fn remove(&self, path: &Path) -> Result<(), String>;
}

pub(crate) trait DisplayPort: Send + Sync {
    fn monitors(&self) -> Vec<MonitorInfo>;
    fn apply(&self, monitors: &[MonitorInfo]) -> Result<(), String>;
}

pub(crate) struct SystemPorts {
    pub(crate) wifi: Arc<dyn WifiPort>,
    pub(crate) bluetooth: Arc<dyn BluetoothPort>,
    pub(crate) vpn: Arc<dyn VpnPort>,
    pub(crate) certificates: Arc<dyn CertificatePort>,
    pub(crate) display: Arc<dyn DisplayPort>,
}

impl SystemPorts {
    pub(crate) fn new(
        wifi: Arc<dyn WifiPort>,
        bluetooth: Arc<dyn BluetoothPort>,
        vpn: Arc<dyn VpnPort>,
        certificates: Arc<dyn CertificatePort>,
        display: Arc<dyn DisplayPort>,
    ) -> Self {
        Self {
            wifi,
            bluetooth,
            vpn,
            certificates,
            display,
        }
    }
}
