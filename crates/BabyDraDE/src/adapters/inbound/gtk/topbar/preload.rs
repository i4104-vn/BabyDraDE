use crate::adapters::inbound::gtk::topbar::island::features::clipboard::service as clipboard_service;
use crate::adapters::inbound::gtk::topbar::island::features::system::{
    battery::service as battery_service,
    bluetooth::service as bluetooth_service,
    brightness::service as brightness_service,
    network::service::NetworkSnapshot,
    volume::service::{read as read_volume, VolumeState},
};
use services::system::{
    get_active_network_info, get_active_window, get_app_display_name_with_pid, get_cpu_temperature,
    get_important_temperatures, is_vpn_active, ActiveNetworkInfo, ActiveWindowInfo, BatteryInfo,
    BatteryReader, MonitorReader, MonitorSnapshot, TemperatureReading,
};

/// Plain data the left pill needs before it can build its widgets.
pub struct LeftPillPreload {
    pub active_window: Option<ActiveWindowInfo>,
    pub active_app_name: String,
}

/// Plain data the top bar needs before it can build its island and status widgets.
pub struct TopbarPreload {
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
    pub tray_cpu_temp: Option<f32>,
    pub tray_temps: Vec<TemperatureReading>,
}

/// Runs on a worker thread; must not touch GTK widgets.
pub(crate) fn load_left() -> LeftPillPreload {
    let active_window = get_active_window();
    let active_app_name = active_window.as_ref().map_or_else(String::new, |info| {
        get_app_display_name_with_pid(&info.app_id, &info.title, info.process_id)
    });
    LeftPillPreload {
        active_window,
        active_app_name,
    }
}

/// Runs on a worker thread; must not touch GTK widgets.
pub(crate) fn load() -> TopbarPreload {
    std::thread::scope(|scope| {
        let volume_job = scope.spawn(read_volume);
        let network_job = scope.spawn(|| {
            let active = get_active_network_info();
            let snapshot = NetworkSnapshot::from_info(&active);
            let vpn = is_vpn_active();
            (active, snapshot, vpn)
        });
        let bluetooth_job = scope.spawn(bluetooth_service::read);
        let hardware_job = scope.spawn(|| {
            let battery = BatteryReader::new().read();
            let island_battery = battery.as_ref().map(|info| battery_service::BatteryInfo {
                percentage: u32::from(info.capacity),
                is_charging: info.is_charging,
                is_ac_only: false,
            });
            let ac_plugged = battery_service::is_ac_plugged();
            let brightness = brightness_service::read();
            let clipboard_revision = clipboard_service::revision();
            let clipboard_enabled = clipboard_service::is_enabled();
            (
                battery,
                island_battery,
                ac_plugged,
                brightness,
                clipboard_revision,
                clipboard_enabled,
            )
        });

        let mut monitor_reader = MonitorReader::new();
        let monitor = monitor_reader.read();
        let tray_cpu_temp = get_cpu_temperature();
        let tray_temps = get_important_temperatures();

        let volume = volume_job.join().unwrap_or(VolumeState {
            volume: 0.0,
            muted: false,
        });
        let (active_network, network, vpn_active) = network_job.join().unwrap_or_else(|_| {
            let fallback = ActiveNetworkInfo {
                network_type: services::system::ActiveNetworkType::Disconnected,
                name: "Disconnected".to_string(),
                ip_address: String::new(),
                is_connected: false,
                icon_name: "wifi".to_string(),
            };
            let snapshot = NetworkSnapshot::from_info(&fallback);
            (fallback, snapshot, false)
        });
        let bluetooth = bluetooth_job.join().unwrap_or_default();
        let (
            battery,
            island_battery,
            ac_plugged,
            brightness,
            clipboard_revision,
            clipboard_enabled,
        ) = hardware_job
            .join()
            .unwrap_or((None, None, false, 0.0, 0, false));

        TopbarPreload {
            volume,
            vpn_active,
            active_network,
            network,
            bluetooth,
            battery,
            island_battery,
            ac_plugged,
            brightness,
            clipboard_revision,
            clipboard_enabled,
            monitor,
            tray_cpu_temp,
            tray_temps,
        }
    })
}
