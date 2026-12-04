use std::time::Instant;

use super::actions;
use super::TopbarOverlay;

impl TopbarOverlay {
    pub(super) fn refresh(&mut self) {
        self.last_refresh = Some(Instant::now());
        self.clock = chrono::Local::now().format("%a, %b %e").to_string();

        let network = services::system::get_active_network_info();
        self.network = if network.is_connected && !network.name.is_empty() {
            network.name
        } else {
            "Offline".to_string()
        };
        self.wifi_enabled = services::system::wifi::get_wifi_enabled();
        self.bluetooth_enabled = actions::bluetooth_enabled();
        self.brightness = services::system::hardware::BacklightReader::new()
            .read()
            .map(|backlight| backlight.percent);
        let (volume, muted) = services::system::get_volume_state();
        self.volume = volume.round().clamp(0.0, 100.0) as u8;
        self.muted = muted;
        self.vpn_connections = services::system::vpn::list_vpn_connections();
        self.vpn_active = self
            .vpn_connections
            .iter()
            .any(|connection| connection.active)
            || services::system::is_vpn_active();
        self.battery = services::system::BatteryReader::new()
            .read()
            .map(|battery| battery.capacity);
        self.media = actions::read_media_title().unwrap_or_default();
        self.tray_items = services::tray::get_tray_items();
        self.clipboard_entries =
            crate::modules::shell::topbar::island::features::clipboard::service::get_entries();
    }
}
