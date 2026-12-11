use crate::domain::island::{signal_strength_percent, NetworkKind, NetworkSnapshot, NetworkStatus};
use services::system::network::{get_active_network_info, ActiveNetworkType};
use std::process::Command;

fn kind_from(active: ActiveNetworkType) -> NetworkKind {
    match active {
        ActiveNetworkType::Wifi => NetworkKind::Wifi,
        ActiveNetworkType::Ethernet => NetworkKind::Ethernet,
        ActiveNetworkType::Disconnected => NetworkKind::Disconnected,
    }
}

pub fn status() -> NetworkStatus {
    let active = get_active_network_info();
    NetworkStatus {
        connected: active.is_connected,
        kind: kind_from(active.network_type),
        name: active.name,
        ip_address: active.ip_address,
    }
}

fn wifi_strength(interface: &str) -> u8 {
    let Ok(output) = Command::new("iw").args(["dev", interface, "link"]).output() else {
        return 0;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let Some(dbm) = text.lines().find_map(|line| {
        line.split("signal:")
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|value| value.parse::<i32>().ok())
    }) else {
        return 0;
    };
    signal_strength_percent(dbm)
}

pub fn snapshot() -> NetworkSnapshot {
    let status = status();
    let strength = if status.kind == NetworkKind::Wifi {
        wifi_strength(&status.name)
    } else {
        0
    };
    NetworkSnapshot::new(status.connected, status.kind, status.name, strength)
}
