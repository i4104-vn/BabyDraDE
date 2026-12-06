use crate::topbar::island::features::clipboard::service as clipboard_service;
use crate::topbar::island::features::system::{
    battery::service as battery_service,
    bluetooth::service as bluetooth_service,
    brightness::service as brightness_service,
    network::service::NetworkSnapshot,
    volume::service::{read as read_volume, VolumeState},
};
use services::system::{
    get_active_network_info, get_active_window, get_app_display_name_with_pid,
    get_monitor_snapshot, is_vpn_active, ActiveNetworkInfo, ActiveWindowInfo, BatteryInfo,
    BatteryReader, MonitorSnapshot, SystemService,
};

/// Plain data the top bar needs before it can build its widgets.
pub struct TopbarPreload {
    pub active_window: Option<ActiveWindowInfo>,
    pub active_app_name: String,
    pub volume: VolumeState,
    pub vpn_active: bool,
    pub active_network: ActiveNetworkInfo,
    pub network: NetworkSnapshot,
    pub bluetooth: Vec<bluetooth_service::BtConnectedDevice>,
    pub battery: Option<BatteryInfo>,
    pub island_battery: Option<battery_service::BatteryInfo>,
    pub ac_plugged: bool,
    pub brightness: f64,
    pub clipboard_revision: u64,
    pub clipboard_enabled: bool,
    pub monitor: MonitorSnapshot,
}

/// Runs on a worker thread; must not touch GTK widgets.
pub(crate) fn load() -> TopbarPreload {
    let active_window = get_active_window();
    let active_app_name = active_window.as_ref().map_or_else(String::new, |info| {
        get_app_display_name_with_pid(&info.app_id, &info.title, info.process_id)
    });

    let volume = read_volume();
    let active_network = get_active_network_info();
    let battery = BatteryReader::new().read();
    let island_battery = battery.as_ref().map(|info| battery_service::BatteryInfo {
        percentage: u32::from(info.capacity),
        is_charging: info.is_charging,
        is_ac_only: false,
    });

    let mut system = SystemService::new();
    let monitor = get_monitor_snapshot(&mut system);

    TopbarPreload {
        active_window,
        active_app_name,
        volume,
        vpn_active: is_vpn_active(),
        network: NetworkSnapshot::from_info(&active_network),
        active_network,
        bluetooth: bluetooth_service::read(),
        battery,
        island_battery,
        ac_plugged: battery_service::is_ac_plugged(),
        brightness: brightness_service::read(),
        clipboard_revision: clipboard_service::revision(),
        clipboard_enabled: clipboard_service::is_enabled(),
        monitor,
    }
}
