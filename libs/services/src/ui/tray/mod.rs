use self::watcher::run;
use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
mod discovery;
mod items;
mod registration;
mod watcher;

pub(super) const ITEM_IFACE: &str = "org.kde.StatusNotifierItem";

const WATCHER_NAME: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const WATCHER_IFACE: &str = "org.kde.StatusNotifierWatcher";
const PROPERTIES_IFACE: &str = "org.freedesktop.DBus.Properties";
const DBUS_NAME: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";
const DBUS_IFACE: &str = "org.freedesktop.DBus";

const REFRESH_INTERVAL: Duration = Duration::from_millis(500);
const RESCAN_INTERVAL: Duration = Duration::from_secs(10);
const MAX_PROBES_PER_CYCLE: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TrayItem {
    pub service: String,
    pub path: String,
    pub icon_name: String,
    pub title: String,
    pub status: String,
    pub item_is_menu: bool,
    pub menu_path: String,
}

impl TrayItem {
    pub fn new(
        service: impl Into<String>,
        path: impl Into<String>,
        icon_name: impl Into<String>,
        title: impl Into<String>,
        status: impl Into<String>,
        item_is_menu: bool,
        menu_path: impl Into<String>,
    ) -> Self {
        Self {
            service: service.into(),
            path: path.into(),
            icon_name: icon_name.into(),
            title: title.into(),
            status: status.into(),
            item_is_menu,
            menu_path: menu_path.into(),
        }
    }
}

const ITEM_ACTIVATION_TIMEOUT_MS: i32 = 1000;

pub(super) type ItemKey = (String, String);

#[derive(Default)]
pub(super) struct HostState {
    pub(super) probed: std::collections::HashMap<String, Option<String>>,
    pub(super) registered: BTreeSet<ItemKey>,
    pub(super) last_probe: Option<std::time::Instant>,
    pub(super) property_subscriptions: BTreeSet<String>,
}

pub(super) static HOST_STATE: OnceLock<Mutex<HostState>> = OnceLock::new();
static SNAPSHOT: OnceLock<Mutex<Vec<TrayItem>>> = OnceLock::new();

fn host_state() -> &'static Mutex<HostState> {
    HOST_STATE.get_or_init(|| Mutex::new(HostState::default()))
}

pub(super) fn snapshot() -> &'static Mutex<Vec<TrayItem>> {
    SNAPSHOT.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn start_tray_host() {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        if let Err(err) = common::threading::spawn_named("babydra-tray-host", run) {
            tracing::warn!("failed to start tray host thread: {err}");
        }
        let _ = host_state();
        let _ = snapshot();
    });
}

pub fn get_tray_items() -> Vec<TrayItem> {
    snapshot()
        .lock()
        .map(|items| items.clone())
        .unwrap_or_default()
}

pub fn activate_item(item: &TrayItem, x: i32, y: i32, button: u32) {
    let service = item.service.clone();
    let path = item.path.clone();
    let item_is_menu = item.item_is_menu;
    let menu_path = item.menu_path.clone();

    let _ = common::threading::spawn_named("babydra-tray-activate", move || {
        let Some(connection) =
            gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()
        else {
            return;
        };

        let method = match button {
            2 => "SecondaryActivate",
            3 => "ContextMenu",
            _ if item_is_menu && menu_path.is_empty() => "ContextMenu",
            _ => "Activate",
        };

        let parameters = gio::glib::Variant::from((x, y));
        if let Err(err) = connection.call_sync(
            Some(&service),
            &path,
            ITEM_IFACE,
            method,
            Some(&parameters),
            None,
            gio::DBusCallFlags::NONE,
            ITEM_ACTIVATION_TIMEOUT_MS,
            gio::Cancellable::NONE,
        ) {
            tracing::debug!("tray item {service}{path} did not handle {method}: {err}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::registration::{first_interface, normalize_identifier};
    use gio::glib::{Variant, VariantDict};

    #[test]
    fn empty_dbus_node_has_no_interface() {
        let node = gio::DBusNodeInfo::for_xml("<node/>").expect("valid empty node XML");
        let err = first_interface(&node).expect_err("empty node has no interfaces");
        assert!(!err.message().is_empty());
    }

    #[test]
    fn identifier_can_be_a_path_or_a_service_name() {
        assert_eq!(
            normalize_identifier(Some(":1.42"), "/org/foo/Tray"),
            (":1.42".to_string(), "/org/foo/Tray".to_string())
        );
        assert_eq!(
            normalize_identifier(Some(":1.42"), "org.foo.Tray"),
            (
                "org.foo.Tray".to_string(),
                "/StatusNotifierItem".to_string()
            )
        );
        assert_eq!(
            normalize_identifier(Some(":1.42"), "org.foo.Tray/Item"),
            ("org.foo.Tray".to_string(), "/Item".to_string())
        );
    }

    #[test]
    fn properties_dict_unwraps_variant_values() {
        let properties = VariantDict::new(None);
        properties.insert("Status", Variant::from("Active"));
        properties.insert("ItemIsMenu", Variant::from(true));
        let asv = properties.end();

        let parsed = VariantDict::new(Some(&asv));
        assert_eq!(
            parsed.lookup::<String>("Status").ok().flatten().as_deref(),
            Some("Active")
        );
        assert_eq!(
            parsed.lookup::<bool>("ItemIsMenu").ok().flatten(),
            Some(true)
        );
    }
}
