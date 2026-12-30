mod signal;
mod ssid;
pub mod stats;

#[cfg(test)]
mod tests;
pub use signal::{nmcli_signal_percent, proc_wireless_dbm};
use ssid::wifi_ssid;
pub use stats::{InterfaceStats, NetworkInfo, NetworkReader};
use std::fs;
use std::path::Path;
use std::process::Command;

const BYTES_PER_MIB: f64 = 1_048_576.0;
const BYTES_PER_KIB: f64 = 1024.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveNetworkType {
    Wifi,
    Ethernet,
    Disconnected,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActiveNetworkInfo {
    pub network_type: ActiveNetworkType,
    pub name: String,
    pub interface: String,
    pub ip_address: String,
    pub is_connected: bool,
    pub icon_name: String,
}

pub fn format_speed(bytes_per_sec: f64) -> String {
    match true {
        _ if bytes_per_sec >= BYTES_PER_MIB => {
            format!("{:.1} MB/s", bytes_per_sec / BYTES_PER_MIB)
        }
        _ if bytes_per_sec >= BYTES_PER_KIB => {
            format!("{:.0} KB/s", bytes_per_sec / BYTES_PER_KIB)
        }
        _ => format!("{:.0} B/s", bytes_per_sec),
    }
}

pub fn get_active_network_info() -> ActiveNetworkInfo {
    let mut wifi_iface = None;
    let mut wired_iface = None;

    if let Ok(entries) = fs::read_dir("/sys/class/net") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if is_virtual_interface(&name) {
                continue;
            }

            let path = entry.path();
            let is_up = fs::read_to_string(path.join("operstate"))
                .map(|state| state.trim() == "up")
                .unwrap_or(false);
            if !is_up {
                continue;
            }

            if is_wifi_interface(&path, &name) {
                wifi_iface = Some(name);
                break;
            }
            if wired_iface.is_none() {
                wired_iface = Some(name);
            }
        }
    }

    let active = wifi_iface
        .map(|name| (name, true))
        .or_else(|| wired_iface.map(|name| (name, false)));
    let Some((iface, is_wifi)) = active else {
        return ActiveNetworkInfo {
            network_type: ActiveNetworkType::Disconnected,
            name: "Disconnected".to_string(),
            interface: String::new(),
            ip_address: "".to_string(),
            is_connected: false,
            icon_name: "wifi".to_string(),
        };
    };

    let ip = interface_ip(&iface).unwrap_or_else(|| "127.0.0.1".to_string());
    if is_wifi {
        let ssid = wifi_ssid().unwrap_or_else(|| "Wi-Fi".to_string());
        ActiveNetworkInfo {
            network_type: ActiveNetworkType::Wifi,
            name: ssid,
            interface: iface,
            ip_address: ip,
            is_connected: true,
            icon_name: "wifi".to_string(),
        }
    } else {
        ActiveNetworkInfo {
            network_type: ActiveNetworkType::Ethernet,
            name: "Ethernet".to_string(),
            interface: iface,
            ip_address: ip,
            is_connected: true,
            icon_name: "ethernet".to_string(),
        }
    }
}

fn is_virtual_interface(name: &str) -> bool {
    name == "lo"
        || name.starts_with("docker")
        || name.starts_with("veth")
        || name.starts_with("virbr")
        || name.starts_with("br-")
        || name.starts_with("cni")
        || name.starts_with("flannel")
        || name.starts_with("dummy")
}

fn is_wifi_interface(path: &Path, name: &str) -> bool {
    path.join("wireless").exists() || path.join("phy80211").exists() || name.starts_with("wl")
}

fn interface_ip(iface: &str) -> Option<String> {
    if let Ok(output) = Command::new("ip")
        .args(["-4", "addr", "show", iface])
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("inet ") {
                if let Some(ip_cidr) = trimmed.split_whitespace().nth(1) {
                    if let Some(ip) = ip_cidr.split('/').next() {
                        return Some(ip.to_string());
                    }
                }
            }
        }
    }
    None
}
