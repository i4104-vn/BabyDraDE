use crate::application::ports::{
    AppMenuCommandPort, AppMenuReadPort, AudioCommandPort, AudioReadPort, BatteryReadPort,
    BluetoothCommandPort, BluetoothReadPort, BrightnessCommandPort, BrightnessReadPort,
    ClipboardCommandPort, ClipboardReadPort, ImeCommandPort, MediaCommandPort, MediaReadPort,
    MetricsReadPort, NetworkCommandPort, NetworkReadPort, NightLightCommandPort,
    NightLightReadPort, SettingsCommandPort, TrayCommandPort, TrayReadPort, WindowCommandPort,
    WindowReadPort,
};
use crate::domain::island::{
    BatteryReading, ClipboardEntry, ConnectedDevice, NetworkSnapshot, NetworkStatus, VolumeState,
};
use crate::domain::topbar::{
    HostDetails, MenuAction, MenuItem, StorageUsage, SystemMetrics, Temperature, TrayItem,
};
use common::protocol::{ActiveWindowInfo, WindowAction};
use std::sync::{Mutex, MutexGuard};

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Default)]
pub struct InMemoryTopbarAdapter {
    pub active_window: Mutex<Option<ActiveWindowInfo>>,
    pub host_details: Mutex<HostDetails>,
    pub volume: Mutex<VolumeState>,
    pub brightness: Mutex<f64>,
    pub night_light: Mutex<bool>,
    pub bluetooth_enabled: Mutex<bool>,
    pub vpn_active: Mutex<bool>,
    pub airplane_mode: Mutex<bool>,
    pub active_network: Mutex<NetworkStatus>,
    pub network_snapshot: Mutex<NetworkSnapshot>,
    pub battery: Mutex<Option<BatteryReading>>,
    pub ac_online: Mutex<bool>,
    pub clipboard_revision: Mutex<u64>,
    pub clipboard_enabled: Mutex<bool>,
    pub metrics: Mutex<SystemMetrics>,
    pub cpu_temp: Mutex<Option<f32>>,
    pub temperatures: Mutex<Vec<Temperature>>,
    pub last_ime_language: Mutex<Option<String>>,
}

impl WindowReadPort for InMemoryTopbarAdapter {
    fn active_window(&self) -> Option<ActiveWindowInfo> {
        lock(&self.active_window).clone()
    }

    fn app_display_name(&self, window: &ActiveWindowInfo) -> String {
        window.app_id.clone()
    }
}

impl WindowCommandPort for InMemoryTopbarAdapter {
    fn close_window(&self, _app_id: &str, _title: &str) {}
    fn request_window_action(&self, _action: WindowAction) {}
}

impl AudioReadPort for InMemoryTopbarAdapter {
    fn volume_state(&self) -> VolumeState {
        *self
            .volume
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn volume_output_name(&self) -> Option<String> {
        None
    }
}

impl AudioCommandPort for InMemoryTopbarAdapter {
    fn set_volume(&self, volume: f64) {
        let mut state = self
            .volume
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *state = VolumeState::new(volume, state.muted());
    }

    fn set_muted(&self, muted: bool) {
        let mut state = self
            .volume
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *state = VolumeState::new(state.volume(), muted);
    }
}

impl BrightnessReadPort for InMemoryTopbarAdapter {
    fn brightness(&self) -> f64 {
        *self
            .brightness
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl BrightnessCommandPort for InMemoryTopbarAdapter {
    fn set_brightness(&self, brightness: f64) {
        *self
            .brightness
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = brightness;
    }
}

impl NightLightReadPort for InMemoryTopbarAdapter {
    fn night_light_active(&self) -> bool {
        *self
            .night_light
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl NightLightCommandPort for InMemoryTopbarAdapter {
    fn set_night_light_active(&self, enabled: bool) {
        *self
            .night_light
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = enabled;
    }
}

impl NetworkReadPort for InMemoryTopbarAdapter {
    fn vpn_active(&self) -> bool {
        *self
            .vpn_active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn active_network(&self) -> NetworkStatus {
        lock(&self.active_network).clone()
    }

    fn network_snapshot(&self) -> NetworkSnapshot {
        lock(&self.network_snapshot).clone()
    }

    fn network_speed(&self) -> (f32, f32) {
        (0.0, 0.0)
    }

    fn airplane_mode_enabled(&self) -> bool {
        *self
            .airplane_mode
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl NetworkCommandPort for InMemoryTopbarAdapter {
    fn set_airplane_mode(&self, enabled: bool) {
        *self
            .airplane_mode
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = enabled;
    }
}

impl BluetoothReadPort for InMemoryTopbarAdapter {
    fn connected_devices(&self) -> Vec<ConnectedDevice> {
        Vec::new()
    }

    fn bluetooth_enabled(&self) -> bool {
        *self
            .bluetooth_enabled
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl BluetoothCommandPort for InMemoryTopbarAdapter {
    fn set_bluetooth_enabled(&self, enabled: bool) {
        *self
            .bluetooth_enabled
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = enabled;
    }
}

impl ImeCommandPort for InMemoryTopbarAdapter {
    fn set_ime_language(&self, language: &str) {
        *self
            .last_ime_language
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(language.to_string());
    }

    fn set_ime_method(&self, _method: &str) {}
    fn set_ime_charset(&self, _charset: &str) {}
}

impl MediaReadPort for InMemoryTopbarAdapter {
    fn media_metadata(&self) -> Option<String> {
        None
    }

    fn media_artwork(&self, _url: &str) -> Option<Vec<u8>> {
        None
    }
}

impl MediaCommandPort for InMemoryTopbarAdapter {
    fn control_media(&self, _command: &str) {}
}

impl ClipboardReadPort for InMemoryTopbarAdapter {
    fn clipboard_revision(&self) -> u64 {
        *self
            .clipboard_revision
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn clipboard_enabled(&self) -> bool {
        *self
            .clipboard_enabled
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn clipboard_history(&self) -> Vec<ClipboardEntry> {
        Vec::new()
    }

    fn clipboard_max_items(&self) -> usize {
        20
    }
}

impl ClipboardCommandPort for InMemoryTopbarAdapter {
    fn copy_clipboard(&self, _entry: &ClipboardEntry) {}
}

impl MetricsReadPort for InMemoryTopbarAdapter {
    fn system_metrics(&self) -> SystemMetrics {
        *self
            .metrics
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn cpu_temperature(&self) -> Option<f32> {
        *self
            .cpu_temp
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn temperatures(&self) -> Vec<Temperature> {
        lock(&self.temperatures).clone()
    }

    fn host_details(&self) -> HostDetails {
        lock(&self.host_details).clone()
    }

    fn root_usage(&self) -> Option<StorageUsage> {
        None
    }
}

impl BatteryReadPort for InMemoryTopbarAdapter {
    fn battery(&self) -> Option<BatteryReading> {
        lock(&self.battery).clone()
    }

    fn ac_online(&self) -> bool {
        *self
            .ac_online
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl TrayReadPort for InMemoryTopbarAdapter {
    fn tray_items(&self) -> Vec<TrayItem> {
        Vec::new()
    }

    fn tray_menu_items(&self, _service: &str, _path: &str) -> Option<Vec<MenuItem>> {
        None
    }
}

impl TrayCommandPort for InMemoryTopbarAdapter {
    fn activate_tray_item(&self, _item: &TrayItem, _x: i32, _y: i32, _button: u32) {}
    fn activate_tray_menu_item(&self, _service: &str, _path: &str, _item_id: i32) {}
}

impl AppMenuReadPort for InMemoryTopbarAdapter {
    fn find_app_menu_service(
        &self,
        _app_id: &str,
        _process_id: Option<u32>,
    ) -> Option<(String, String)> {
        None
    }

    fn app_menu_items(&self, _service: &str, _path: &str) -> Option<Vec<MenuItem>> {
        None
    }
}

impl AppMenuCommandPort for InMemoryTopbarAdapter {
    fn activate_app_menu_item(
        &self,
        _service: &str,
        _path: &str,
        _item_id: i32,
        _action: Option<&MenuAction>,
    ) {
    }
}

impl SettingsCommandPort for InMemoryTopbarAdapter {
    fn launch_settings_app(&self) {}
}
