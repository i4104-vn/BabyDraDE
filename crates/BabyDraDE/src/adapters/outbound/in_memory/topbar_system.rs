use super::topbar::{lock, InMemoryTopbarAdapter};
use crate::application::ports::{
    BatteryReadPort, BluetoothCommandPort, BluetoothReadPort, ClipboardCommandPort,
    ClipboardReadPort, ImeCommandPort, MediaCommandPort, MediaReadPort, MetricsReadPort,
    SettingsCommandPort, TrayCommandPort, TrayReadPort,
};
use crate::domain::island::{BatteryReading, ClipboardEntry, ConnectedDevice};
use crate::domain::topbar::{
    HostDetails, MenuItem, StorageUsage, SystemMetrics, Temperature, TrayItem,
};

impl BluetoothReadPort for InMemoryTopbarAdapter {
    fn connected_devices(&self) -> Vec<ConnectedDevice> {
        Vec::new()
    }

    fn bluetooth_enabled(&self) -> bool {
        *lock(&self.bluetooth_enabled)
    }
}

impl BluetoothCommandPort for InMemoryTopbarAdapter {
    fn set_bluetooth_enabled(&self, state: common::enums::BluetoothPowerState) {
        *lock(&self.bluetooth_enabled) =
            matches!(state, common::enums::BluetoothPowerState::Enabled);
    }
}

impl ImeCommandPort for InMemoryTopbarAdapter {
    fn set_ime_language(&self, language: &str) {
        *lock(&self.last_ime_language) = Some(language.to_string());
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
        *lock(&self.clipboard_revision)
    }

    fn clipboard_enabled(&self) -> bool {
        *lock(&self.clipboard_enabled)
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
        *lock(&self.metrics)
    }

    fn cpu_temperature(&self) -> Option<f32> {
        *lock(&self.cpu_temp)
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
        *lock(&self.ac_online)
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

impl SettingsCommandPort for InMemoryTopbarAdapter {
    fn launch_settings_app(&self) {}
}
