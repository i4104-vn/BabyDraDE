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

fn parse_nmcli_active_signal(output: &str) -> Option<u8> {
    output.lines().find_map(|line| {
        let rest = line.strip_prefix('*')?;
        let (_, signal) = rest.rsplit_once(':')?;
        signal.trim().parse::<u8>().ok()
    })
}

fn nmcli_signal_percent(interface: &str) -> Option<u8> {
    let output = Command::new("nmcli")
        .env("LC_ALL", "C")
        .args([
            "-t",
            "-f",
            "IN-USE,SSID,SIGNAL",
            "dev",
            "wifi",
            "list",
            "ifname",
            interface,
            "--rescan",
            "no",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_nmcli_active_signal(&String::from_utf8_lossy(&output.stdout))
}

fn parse_proc_wireless_level(output: &str, interface: &str) -> Option<i32> {
    for line in output.lines() {
        let Some((iface, rest)) = line.split_once(':') else {
            continue;
        };
        if iface.trim() != interface {
            continue;
        }
        let level = rest.split_whitespace().nth(2)?;
        let dbm: i32 = level.trim_end_matches('.').parse().ok()?;
        return (dbm < 0).then_some(dbm);
    }
    None
}

fn proc_wireless_dbm(interface: &str) -> Option<i32> {
    let output = std::fs::read_to_string("/proc/net/wireless").ok()?;
    parse_proc_wireless_level(&output, interface)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nmcli_active_row_yields_its_signal_percent() {
        let output = ":Neighbor AP:85\n*:Cloud_Wi-Fi5:61\n:Other:40\n";
        assert_eq!(parse_nmcli_active_signal(output), Some(61));
    }

    #[test]
    fn nmcli_signal_tolerates_colons_in_the_ssid() {
        let output = "*:Cafe\\: Wifi:5G:73\n";
        assert_eq!(parse_nmcli_active_signal(output), Some(73));
    }

    #[test]
    fn nmcli_signal_is_none_without_an_active_row() {
        assert_eq!(parse_nmcli_active_signal(":Neighbor:85\n"), None);
        assert_eq!(parse_nmcli_active_signal(""), None);
        assert_eq!(parse_nmcli_active_signal("*:SSID:not-a-number\n"), None);
    }

    #[test]
    fn proc_wireless_level_yields_the_interface_dbm() {
        let output = concat!(
            "Inter-| sta-|   Quality        |   Discarded packets               | Missed | WE\n",
            " face | tus | link level noise |  nwid  crypt   frag  retry   misc | beacon | 22\n",
            " wlan0: 0000   47.  -63.  -256        0      0      0      2    112        0\n",
        );
        assert_eq!(parse_proc_wireless_level(output, "wlan0"), Some(-63));
        assert_eq!(parse_proc_wireless_level(output, "wlan1"), None);
    }

    #[test]
    fn proc_wireless_level_rejects_non_dbm_readings() {
        let positive =
            " wlan0: 0000   47.   63.  -256        0      0      0      2    112        0\n";
        assert_eq!(parse_proc_wireless_level(positive, "wlan0"), None);
        assert_eq!(parse_proc_wireless_level("", "wlan0"), None);
    }
}
