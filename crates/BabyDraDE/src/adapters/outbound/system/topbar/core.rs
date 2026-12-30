use crate::adapters::outbound::protocol;
use common::constants::application::BABYDRA_APPLICATION_ID;
use common::constants::island::ISLAND_SHORTCUTS;
use common::constants::topbar::{ISLAND_BUS_NAME, ISLAND_INTERFACE, ISLAND_OBJECT_PATH};
use common::protocol::Request;
use gtk4::glib;
use services::config;
use services::system::monitor::MonitorReader;
use services::system::network::NetworkReader;
use services::system::shortcuts::{ShortcutClient, ShortcutTarget};
use services::tray::start_tray_host;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

static SHORTCUTS_REGISTERED: AtomicBool = AtomicBool::new(false);
const ISLAND_SHORTCUT_RETRY_DELAY: Duration = Duration::from_secs(1);

pub struct SystemTopbarAdapter {
    pub(super) network_reader: Mutex<NetworkReader>,
    pub(super) monitor_reader: Mutex<MonitorReader>,
}

impl Default for SystemTopbarAdapter {
    fn default() -> Self {
        Self {
            network_reader: Mutex::new(NetworkReader::new()),
            monitor_reader: Mutex::new(MonitorReader::new()),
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
        if SHORTCUTS_REGISTERED.load(Ordering::Acquire) {
            return;
        }

        let client = ShortcutClient::new(BABYDRA_APPLICATION_ID);
        let mut registered = 0;
        for (id, combo, method) in ISLAND_SHORTCUTS {
            let target = ShortcutTarget::Command(format!(
                concat!(
                    "gdbus call --session --dest {} --object-path {} ",
                    "--method {}.{}"
                ),
                ISLAND_BUS_NAME, ISLAND_OBJECT_PATH, ISLAND_INTERFACE, method
            ));
            if let Err(error) = client.bind(id, combo, target) {
                tracing::warn!("cannot register island shortcut {id}: {error}");
            } else {
                registered += 1;
            }
        }

        if registered == ISLAND_SHORTCUTS.len() {
            SHORTCUTS_REGISTERED.store(true, Ordering::Release);
            tracing::info!(
                "published {} island shortcuts to the compositor",
                ISLAND_SHORTCUTS.len()
            );
        } else {
            tracing::warn!(
                "published {registered}/{} island shortcuts; retrying in {}s",
                ISLAND_SHORTCUTS.len(),
                ISLAND_SHORTCUT_RETRY_DELAY.as_secs()
            );
            glib::timeout_add_local_once(
                ISLAND_SHORTCUT_RETRY_DELAY,
                Self::register_island_shortcuts,
            );
        }
    }
}

pub(super) fn send_wm_request(request: &Request) {
    if let Ok(bus) = protocol::bus() {
        let _ = bus.request("wm", request);
    }
}
