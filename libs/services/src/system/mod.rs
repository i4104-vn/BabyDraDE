pub mod bluetooth;
pub mod certificates;
pub mod clipboard;
pub mod dbus_menu;
pub mod display;
pub mod env;
pub mod filedialog;
pub mod hardware;
pub mod host;
pub mod media;
pub mod monitor;
pub mod network;
pub mod packages;
pub mod power;
pub mod resources;
pub mod shortcuts;
pub mod temperature;
pub mod volume;
pub mod vpn;
pub mod wifi;
pub mod window;
pub use clipboard::{clear_history, history, store_selection, ClipboardEntry};
pub use dbus_menu::{
    activate_dbus_menu_item, fetch_dbus_menu, fetch_dbus_menu_with_prepared_submenus, DbusMenuItem,
};
pub use hardware::{
    BacklightInfo, BacklightReader, BatteryInfo, BatteryReader, BatteryStatus, ThermalInfo,
    ThermalReader, ThermalZone,
};
pub use host::{HostInfo, HostInfoReader, UptimeInfo, UptimeReader};
pub use monitor::{get_monitor_snapshot, MonitorReader, MonitorSnapshot};
pub use network::{
    format_speed, get_active_network_info, ActiveNetworkInfo, ActiveNetworkType, InterfaceStats,
    NetworkInfo, NetworkReader,
};
pub use resources::{
    CpuInfo, CpuReader, DiskInfo, DiskReader, GpuReader, MemoryInfo, MemoryReader,
};
pub use shortcuts::{read_all, ShortcutClient, ShortcutError, ShortcutTarget};
pub use temperature::{
    get_all_temperatures, get_cpu_temperature, get_important_temperatures, TemperatureReading,
};
pub use volume::{
    get_active_output_name, get_volume_state, set_mute, set_muted, set_volume, AudioBackend,
    MuteState,
};
pub use vpn::is_vpn_active;
pub use window::{
    activate_window_by_app, close_all_windows_by_app, close_window_by_app, get_active_window,
    get_app_display_name, get_app_display_name_with_pid, get_windows, launch_app_window,
    maximize_active_window, minimize_active_window, send_window_action,
    toggle_fullscreen_active_window, ActiveWindowInfo,
};

#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct SystemSnapshot {
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub battery: Option<BatteryInfo>,
    pub backlight: Option<BacklightInfo>,
    pub thermal: ThermalInfo,
    pub disk: Option<DiskInfo>,
    pub network: NetworkInfo,
    pub uptime: UptimeInfo,
}

#[derive(Debug, Clone)]
pub struct SystemService {
    cpu: CpuReader,
    gpu: GpuReader,
    memory: MemoryReader,
    battery: BatteryReader,
    backlight: BacklightReader,
    thermal: ThermalReader,
    disk: DiskReader,
    network: NetworkReader,
    uptime: UptimeReader,
}

impl Default for SystemService {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemService {
    pub fn new() -> Self {
        Self {
            cpu: CpuReader::new(),
            gpu: GpuReader::new(),
            memory: MemoryReader::new(),
            battery: BatteryReader::new(),
            backlight: BacklightReader::new(),
            thermal: ThermalReader::new(),
            disk: DiskReader::default(),
            network: NetworkReader::new(),
            uptime: UptimeReader::new(),
        }
    }

    pub fn cpu(&self) -> &CpuReader {
        &self.cpu
    }

    pub fn cpu_mut(&mut self) -> &mut CpuReader {
        &mut self.cpu
    }

    pub fn gpu(&self) -> &GpuReader {
        &self.gpu
    }

    pub fn memory(&self) -> &MemoryReader {
        &self.memory
    }

    pub fn battery(&self) -> &BatteryReader {
        &self.battery
    }

    pub fn backlight(&self) -> &BacklightReader {
        &self.backlight
    }

    pub fn thermal(&self) -> &ThermalReader {
        &self.thermal
    }

    pub fn disk(&self) -> &DiskReader {
        &self.disk
    }

    pub fn network(&self) -> &NetworkReader {
        &self.network
    }

    pub fn uptime(&self) -> &UptimeReader {
        &self.uptime
    }

    pub fn snapshot(&mut self) -> SystemSnapshot {
        SystemSnapshot {
            cpu: self.cpu.read(),
            memory: self.memory.read(),
            battery: self.battery.read(),
            backlight: self.backlight.read(),
            thermal: self.thermal.read(),
            disk: self.disk.read(),
            network: self.network.read(),
            uptime: self.uptime.read(),
        }
    }
}
