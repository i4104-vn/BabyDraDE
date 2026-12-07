use super::device::night_light;
use super::monitor::{host, metrics};
use super::{battery, bluetooth, brightness, network, volume};
use crate::adapters::outbound::{clipboard, media, protocol::bus, tray};
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::domain::island::{
    BatteryReading, ClipboardEntry, ConnectedDevice, NetworkSnapshot, NetworkStatus, VolumeState,
};
use crate::domain::topbar::{
    ActiveWindow, HostDetails, MenuAction, MenuItem, StorageUsage, SystemMetrics, Temperature,
    TrayItem,
};
use common::constants::application::BABYDRA_APPLICATION_ID;
use common::constants::island::ISLAND_SHORTCUTS;
use common::constants::topbar::{ISLAND_BUS_NAME, ISLAND_INTERFACE, ISLAND_OBJECT_PATH};
use common::protocol::{Request, WindowAction};
use common::threading;
use gtk4::glib;
use services::config;
use services::config::load_clipboard_config;
use services::system::dbus_menu::find_app_menu_service;
use services::system::network::NetworkReader;
use services::system::shortcuts::{ShortcutClient, ShortcutTarget};
use services::system::volume as system_volume;
use services::system::volume::get_active_output_name;
use services::system::{
    activate_dbus_menu_item, close_window_by_app, get_active_window, get_app_display_name_with_pid,
    get_cpu_temperature, is_vpn_active, MonitorReader,
};
use services::tray::start_tray_host;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::{env, path::PathBuf, process::Command, time::Duration};

static SHORTCUTS_REGISTERED: AtomicBool = AtomicBool::new(false);

pub struct SystemTopbarAdapter {
    network_reader: Mutex<NetworkReader>,
}

impl Default for SystemTopbarAdapter {
    fn default() -> Self {
        Self {
            network_reader: Mutex::new(NetworkReader::new()),
        }
    }
}

impl SystemTopbarAdapter {
    pub fn initialize_runtime() {
        config::ensure_babydra_dirs();
        Self::register_island_shortcuts();
        glib::timeout_add_local_once(Duration::ZERO, start_tray_host);
    }

    fn register_island_shortcuts() {
        if SHORTCUTS_REGISTERED.swap(true, Ordering::SeqCst) {
            return;
        }

        let client = ShortcutClient::new(BABYDRA_APPLICATION_ID);
        for (id, combo, method) in ISLAND_SHORTCUTS {
            let target = ShortcutTarget::Command(format!(
                "gdbus call --session --dest {ISLAND_BUS_NAME} --object-path {ISLAND_OBJECT_PATH} --method {ISLAND_INTERFACE}.{method}"
            ));
            if let Err(error) = client.bind(id, combo, target) {
                tracing::warn!("cannot register island shortcut {id}: {error}");
            }
        }
        tracing::info!(
            "published {} island shortcuts to the compositor",
            ISLAND_SHORTCUTS.len()
        );
    }
}

impl TopbarReadPort for SystemTopbarAdapter {
    fn active_window(&self) -> Option<ActiveWindow> {
        get_active_window().map(|window| ActiveWindow {
            app_id: window.app_id,
            title: window.title,
            process_id: window.process_id,
        })
    }

    fn app_display_name(&self, window: &ActiveWindow) -> String {
        get_app_display_name_with_pid(&window.app_id, &window.title, window.process_id)
    }

    fn volume_state(&self) -> VolumeState {
        volume::state()
    }

    fn vpn_active(&self) -> bool {
        is_vpn_active()
    }

    fn active_network(&self) -> NetworkStatus {
        network::status()
    }

    fn network_snapshot(&self) -> NetworkSnapshot {
        network::snapshot()
    }

    fn connected_devices(&self) -> Vec<ConnectedDevice> {
        bluetooth::connected_devices()
    }

    fn bluetooth_enabled(&self) -> bool {
        bluetooth::enabled()
    }

    fn night_light_active(&self) -> bool {
        night_light::active()
    }

    fn battery(&self) -> Option<BatteryReading> {
        battery::read()
    }

    fn ac_online(&self) -> bool {
        battery::ac_online()
    }

    fn brightness(&self) -> f64 {
        brightness::read()
    }

    fn clipboard_revision(&self) -> u64 {
        clipboard::revision()
    }

    fn clipboard_enabled(&self) -> bool {
        load_clipboard_config().enabled
    }

    fn clipboard_history(&self) -> Vec<ClipboardEntry> {
        clipboard::history()
    }

    fn clipboard_max_items(&self) -> usize {
        load_clipboard_config().max_items.max(1)
    }

    fn media_metadata(&self) -> Option<String> {
        media::metadata()
    }

    fn media_artwork(&self, url: &str) -> Option<Vec<u8>> {
        media::artwork(url)
    }

    fn system_metrics(&self) -> SystemMetrics {
        let mut reader = MonitorReader::new();
        let snapshot = reader.read();
        SystemMetrics {
            cpu_percent: snapshot.cpu_percent,
            ram_percent: snapshot.ram_percent,
            ram_used_gb: snapshot.ram_used_gb,
            ram_total_gb: snapshot.ram_total_gb,
            gpu_percent: snapshot.gpu_percent,
        }
    }

    fn cpu_temperature(&self) -> Option<f32> {
        get_cpu_temperature()
    }

    fn temperatures(&self) -> Vec<Temperature> {
        metrics::important()
    }

    fn host_details(&self) -> HostDetails {
        host::read()
    }

    fn root_usage(&self) -> Option<StorageUsage> {
        metrics::root_usage()
    }

    fn network_speed(&self) -> (f32, f32) {
        let snapshot = self
            .network_reader
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .read();
        (snapshot.rx_speed_bps, snapshot.tx_speed_bps)
    }

    fn volume_output_name(&self) -> Option<String> {
        get_active_output_name()
    }

    fn tray_items(&self) -> Vec<TrayItem> {
        tray::items()
    }

    fn find_app_menu_service(
        &self,
        app_id: &str,
        process_id: Option<u32>,
    ) -> Option<(String, String)> {
        find_app_menu_service(app_id, process_id)
    }

    fn app_menu_items(&self, service: &str, path: &str) -> Option<Vec<MenuItem>> {
        tray::app_menu(service, path)
    }

    fn tray_menu_items(&self, service: &str, path: &str) -> Option<Vec<MenuItem>> {
        tray::menu(service, path)
    }
}

impl TopbarCommandPort for SystemTopbarAdapter {
    fn activate_app_menu_item(
        &self,
        service: &str,
        path: &str,
        item_id: i32,
        action: Option<&MenuAction>,
    ) {
        tray::activate_app_menu(service, path, item_id, action);
    }

    fn activate_tray_item(&self, item: &TrayItem, x: i32, y: i32, button: u32) {
        tray::activate(item, x, y, button);
    }

    fn activate_tray_menu_item(&self, service: &str, path: &str, item_id: i32) {
        activate_dbus_menu_item(service, path, item_id);
    }

    fn set_ime_language(&self, language: &str) {
        if let Ok(bus) = bus::bus() {
            let _ = bus.request(
                "wm",
                &Request::ImeSetLanguage {
                    language: language.to_string(),
                },
            );
        }
    }

    fn set_ime_method(&self, method: &str) {
        if let Ok(bus) = bus::bus() {
            let _ = bus.request(
                "wm",
                &Request::ImeSetMethod {
                    method: method.to_string(),
                },
            );
        }
    }

    fn set_ime_charset(&self, charset: &str) {
        if let Ok(bus) = bus::bus() {
            let _ = bus.request(
                "wm",
                &Request::ImeSetCharset {
                    charset: charset.to_string(),
                },
            );
        }
    }

    fn set_bluetooth_enabled(&self, enabled: bool) {
        bluetooth::set_enabled(enabled);
    }

    fn set_night_light_active(&self, enabled: bool) {
        night_light::set(enabled);
    }

    fn set_volume(&self, value: f64) {
        system_volume::set_volume(value);
    }

    fn set_muted(&self, muted: bool) {
        system_volume::set_muted(muted);
    }

    fn set_brightness(&self, brightness: f64) {
        super::brightness::set(brightness);
    }

    fn launch_settings_app(&self) {
        let _ = threading::spawn_named("babydra-settings-launch", || {
            if Command::new("babydra-settings").spawn().is_ok() {
                return;
            }
            if let Ok(exe_path) = env::current_exe() {
                if let Some(parent) = exe_path.parent() {
                    let local_settings = parent.join("babydra-settings");
                    if local_settings.exists() && Command::new(&local_settings).spawn().is_ok() {
                        return;
                    }
                }
            }
            if let Ok(home) = env::var("HOME") {
                let user_bin = PathBuf::from(home).join(".local/bin/babydra-settings");
                let _ = Command::new(user_bin).spawn();
            }
        });
    }

    fn copy_clipboard(&self, entry: &ClipboardEntry) {
        clipboard::copy_to_system(entry);
    }

    fn control_media(&self, command: &str) {
        let _ = Command::new("playerctl").arg(command).spawn();
    }

    fn close_window(&self, app_id: &str, title: &str) {
        close_window_by_app(app_id, title);
    }

    fn request_window_action(&self, action: WindowAction) {
        if let Ok(bus) = bus::bus() {
            let _ = bus.request("wm", &Request::WindowAction { action });
        }
    }
}
