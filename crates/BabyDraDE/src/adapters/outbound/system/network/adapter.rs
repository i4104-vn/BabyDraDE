use crate::domain::island::{signal_strength_percent, NetworkKind, NetworkSnapshot, NetworkStatus};
use services::system::network::{
    get_active_network_info, nmcli_signal_percent, proc_wireless_dbm, ActiveNetworkType,
};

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
    if interface.is_empty() {
        return 0;
    }
    if let Some(percent) = nmcli_signal_percent(interface) {
        return percent;
    }
    proc_wireless_dbm(interface).map_or(0, signal_strength_percent)
}

pub fn snapshot() -> NetworkSnapshot {
    let active = get_active_network_info();
    let kind = kind_from(active.network_type);
    let strength = if kind == NetworkKind::Wifi {
        wifi_strength(&active.interface)
    } else {
        0
    };
    let connection = if active.is_connected {
        common::enums::NetworkConnectionState::Connected
    } else {
        common::enums::NetworkConnectionState::Disconnected
    };
    NetworkSnapshot::new(connection, kind, active.name, strength)
}
