use crate::domain::island::{
    BatteryReading, ClipboardEntry, ConnectedDevice, NetworkSnapshot, NetworkStatus, VolumeState,
};
use crate::domain::topbar::{
    ActiveWindow, HostDetails, MenuItem, StorageUsage, SystemMetrics, Temperature, TrayItem,
};

pub trait TopbarReadPort: Send + Sync {
    fn active_window(&self) -> Option<ActiveWindow>;
    fn app_display_name(&self, window: &ActiveWindow) -> String;
    fn volume_state(&self) -> VolumeState;
    fn vpn_active(&self) -> bool;
    fn active_network(&self) -> NetworkStatus;
    fn network_snapshot(&self) -> NetworkSnapshot;
    fn connected_devices(&self) -> Vec<ConnectedDevice>;
    fn bluetooth_enabled(&self) -> bool;
    fn night_light_active(&self) -> bool;
    fn battery(&self) -> Option<BatteryReading>;
    fn ac_online(&self) -> bool;
    fn brightness(&self) -> f64;
    fn clipboard_revision(&self) -> u64;
    fn clipboard_enabled(&self) -> bool;
    fn clipboard_history(&self) -> Vec<ClipboardEntry>;
    fn clipboard_max_items(&self) -> usize;
    fn media_metadata(&self) -> Option<String>;
    fn media_artwork(&self, url: &str) -> Option<Vec<u8>>;
    fn system_metrics(&self) -> SystemMetrics;
    fn cpu_temperature(&self) -> Option<f32>;
    fn temperatures(&self) -> Vec<Temperature>;
    fn host_details(&self) -> HostDetails;
    fn root_usage(&self) -> Option<StorageUsage>;
    fn network_speed(&self) -> (f32, f32);
    fn volume_output_name(&self) -> Option<String>;
    fn tray_items(&self) -> Vec<TrayItem>;
    fn find_app_menu_service(
        &self,
        app_id: &str,
        process_id: Option<u32>,
    ) -> Option<(String, String)>;
    fn app_menu_items(&self, service: &str, path: &str) -> Option<Vec<MenuItem>>;
    fn tray_menu_items(&self, service: &str, path: &str) -> Option<Vec<MenuItem>>;
}
