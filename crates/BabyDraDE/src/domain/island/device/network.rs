use common::constants::island::{WIFI_STRENGTH_MIN_DBM, WIFI_STRENGTH_RANGE_DBM};
pub use common::enums::{NetworkConnectionState, NetworkKind, WifiSignalLevel};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkStatus {
    pub connected: bool,
    pub kind: NetworkKind,
    pub name: String,
    pub ip_address: String,
}

impl Default for NetworkStatus {
    fn default() -> Self {
        Self::disconnected()
    }
}

impl NetworkStatus {
    pub fn disconnected() -> Self {
        Self {
            connected: false,
            kind: NetworkKind::Disconnected,
            name: "Disconnected".to_string(),
            ip_address: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkSnapshot {
    connected: bool,
    kind: NetworkKind,
    name: String,
    strength: u8,
}

impl Default for NetworkSnapshot {
    fn default() -> Self {
        Self::disconnected()
    }
}

impl NetworkSnapshot {
    pub fn disconnected() -> Self {
        Self {
            connected: false,
            kind: NetworkKind::Disconnected,
            name: "Disconnected".to_string(),
            strength: 0,
        }
    }

    pub fn new(
        connection: NetworkConnectionState,
        kind: NetworkKind,
        name: impl Into<String>,
        strength: u8,
    ) -> Self {
        Self {
            connected: matches!(connection, NetworkConnectionState::Connected),
            kind,
            name: name.into(),
            strength,
        }
    }

    pub fn connected(&self) -> bool {
        self.connected
    }

    pub fn kind(&self) -> NetworkKind {
        self.kind
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn strength(&self) -> u8 {
        self.strength
    }

    #[must_use]
    pub fn signal_level(&self) -> WifiSignalLevel {
        WifiSignalLevel::from_percent(self.strength)
    }

    #[must_use]
    pub fn has_connection_changed_from(&self, previous: &Self) -> bool {
        self.connected != previous.connected
            || self.kind != previous.kind
            || self.name != previous.name
    }
}

pub fn signal_strength_percent(dbm: i32) -> u8 {
    let normalized = i64::from(dbm) - i64::from(WIFI_STRENGTH_MIN_DBM);
    (normalized * 100 / i64::from(WIFI_STRENGTH_RANGE_DBM)).clamp(0, 100) as u8
}

pub fn format_speed(bytes_per_second: f64) -> String {
    if bytes_per_second >= 1_048_576.0 {
        format!("{:.1} MB/s", bytes_per_second / 1_048_576.0)
    } else if bytes_per_second >= 1024.0 {
        format!("{:.1} KB/s", bytes_per_second / 1024.0)
    } else {
        format!("{bytes_per_second:.0} B/s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_strength_clamps_to_percentages() {
        assert_eq!(signal_strength_percent(-90), 0);
        assert_eq!(signal_strength_percent(-60), 50);
        assert_eq!(signal_strength_percent(-30), 100);
    }

    #[test]
    fn disconnected_snapshot_has_no_strength() {
        let snapshot = NetworkSnapshot::disconnected();

        assert!(!snapshot.connected());
        assert_eq!(snapshot.kind(), NetworkKind::Disconnected);
        assert_eq!(snapshot.strength(), 0);
    }

    #[test]
    fn signal_level_quantizes_strength_percent() {
        let low = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Wifi,
            "Home",
            20,
        );
        let normal = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Wifi,
            "Home",
            50,
        );
        let high = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Wifi,
            "Home",
            90,
        );

        assert_eq!(low.signal_level(), WifiSignalLevel::Low);
        assert_eq!(normal.signal_level(), WifiSignalLevel::Normal);
        assert_eq!(high.signal_level(), WifiSignalLevel::High);
    }

    #[test]
    fn connection_change_covers_connect_disconnect_and_network_switch() {
        let disconnected = NetworkSnapshot::disconnected();
        let connected = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Wifi,
            "Home",
            50,
        );
        let other_network = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Wifi,
            "Cafe",
            50,
        );
        let ethernet = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Ethernet,
            "Ethernet",
            0,
        );

        assert!(connected.has_connection_changed_from(&disconnected));
        assert!(disconnected.has_connection_changed_from(&connected));
        assert!(other_network.has_connection_changed_from(&connected));
        assert!(ethernet.has_connection_changed_from(&connected));
    }

    #[test]
    fn signal_only_change_is_not_a_connection_change() {
        let before = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Wifi,
            "Home",
            61,
        );
        let jittered = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Wifi,
            "Home",
            64,
        );
        let tier_changed = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Wifi,
            "Home",
            80,
        );
        let identical = NetworkSnapshot::new(
            NetworkConnectionState::Connected,
            NetworkKind::Wifi,
            "Home",
            61,
        );

        assert!(!jittered.has_connection_changed_from(&before));
        assert!(!tier_changed.has_connection_changed_from(&before));
        assert!(!identical.has_connection_changed_from(&before));
        assert_ne!(jittered.signal_level(), tier_changed.signal_level());
    }
}
