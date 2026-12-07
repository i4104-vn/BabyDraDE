use super::atspi::{activate_atspi_action, atspi_bus_name, fetch_atspi_menu};
use super::parse::parse_layout_variant;
use super::{DbusMenuItem, MenuActionRef};
use gio::glib::Variant;
use std::borrow::Cow;

const SUBMENU_PREPARE_LIMIT: usize = 48;
const PROBE_TIMEOUT_MS: i32 = 180;
const FETCH_TIMEOUT_MS: i32 = 400;
const ABOUT_TO_SHOW_TIMEOUT_MS: i32 = 300;
const ACTIVATE_TIMEOUT_MS: i32 = 500;

#[derive(Debug, Clone)]
pub(crate) struct MenuTarget {
    pub(crate) service: String,
    pub(crate) path: String,
}

impl MenuTarget {
    pub(crate) fn new(service: &str, path: &str) -> Self {
        Self {
            service: service.to_string(),
            path: path.to_string(),
        }
    }
}

pub fn fetch_dbus_menu(service: &str, path: &str) -> Option<Vec<DbusMenuItem>> {
    let conn = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
    fetch_with_conn(&conn, &MenuTarget::new(service, path), FETCH_TIMEOUT_MS)
}

pub fn fetch_dbus_menu_with_prepared_submenus(
    service: &str,
    path: &str,
) -> Option<Vec<DbusMenuItem>> {
    let conn = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
    let target = MenuTarget::new(service, path);
    let _ = about_to_show_with_connection(&conn, &target, 0);
    let initial_items = fetch_with_conn(&conn, &target, FETCH_TIMEOUT_MS)?;

    let mut submenu_ids = Vec::new();
    collect_submenu_ids(&initial_items, &mut submenu_ids);
    for item_id in submenu_ids.into_iter().take(SUBMENU_PREPARE_LIMIT) {
        let _ = about_to_show_with_connection(&conn, &target, item_id);
    }

    fetch_with_conn(&conn, &target, FETCH_TIMEOUT_MS).or(Some(initial_items))
}

pub(super) fn probe_dbus_menu(service: &str, path: &str) -> Option<Vec<DbusMenuItem>> {
    let conn = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
    fetch_with_conn(&conn, &MenuTarget::new(service, path), PROBE_TIMEOUT_MS)
}

fn fetch_with_conn(
    conn: &gio::DBusConnection,
    target: &MenuTarget,
    timeout_ms: i32,
) -> Option<Vec<DbusMenuItem>> {
    let reply = get_layout(conn, target, timeout_ms)?;
    parse_layout_reply(&reply)
}

fn get_layout(conn: &gio::DBusConnection, target: &MenuTarget, timeout_ms: i32) -> Option<Variant> {
    let params = Variant::from((
        0i32,
        -1i32,
        &[
            "label",
            "enabled",
            "visible",
            "type",
            "toggle-type",
            "toggle-state",
            "children-display",
        ][..],
    ));

    conn.call_sync(
        Some(&target.service),
        &target.path,
        "com.canonical.dbusmenu",
        "GetLayout",
        Some(&params),
        None,
        gio::DBusCallFlags::NONE,
        timeout_ms,
        gio::Cancellable::NONE,
    )
    .ok()
}

fn parse_layout_reply(reply: &Variant) -> Option<Vec<DbusMenuItem>> {
    let root_layout: Cow<'_, Variant> = match reply.n_children() {
        0 => return None,
        1 => Cow::Owned(reply.child_value(0)),
        2 => Cow::Owned(reply.child_value(1)),
        _ if reply.child_value(0).get::<i32>().is_some() => Cow::Borrowed(reply),
        _ => Cow::Owned(reply.child_value(1)),
    };
    let root_item = parse_layout_variant(&root_layout)?;
    Some(root_item.children)
}

pub fn fetch_app_menu(service: &str, path: &str) -> Option<Vec<DbusMenuItem>> {
    if let Some(bus_name) = atspi_bus_name(service) {
        fetch_atspi_menu(bus_name, path)
    } else {
        fetch_dbus_menu_with_prepared_submenus(service, path)
    }
}

pub fn activate_app_menu_item(
    service: &str,
    path: &str,
    item_id: i32,
    action: Option<MenuActionRef>,
) {
    if atspi_bus_name(service).is_some() {
        if let Some(action) = action {
            activate_atspi_action(action);
        }
    } else {
        activate_dbus_menu_item(service, path, item_id);
    }
}

fn about_to_show_with_connection(
    conn: &gio::DBusConnection,
    target: &MenuTarget,
    item_id: i32,
) -> bool {
    let params = Variant::from((item_id,));
    conn.call_sync(
        Some(&target.service),
        &target.path,
        "com.canonical.dbusmenu",
        "AboutToShow",
        Some(&params),
        None,
        gio::DBusCallFlags::NONE,
        ABOUT_TO_SHOW_TIMEOUT_MS,
        gio::Cancellable::NONE,
    )
    .is_ok()
}

fn collect_submenu_ids(items: &[DbusMenuItem], ids: &mut Vec<i32>) {
    for item in items {
        if item.visible && !item.is_separator {
            ids.push(item.id);
        }
        collect_submenu_ids(&item.children, ids);
    }
}

pub fn activate_dbus_menu_item(service: &str, path: &str, item_id: i32) {
    let target = MenuTarget::new(service, path);

    let _ = common::threading::spawn_named("babydra-dbus-menu-activate", move || {
        if let Ok(conn) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) {
            let empty_val = Variant::from("");
            let params = Variant::from((item_id, "clicked", empty_val, 0u32));

            let _ = conn.call_sync(
                Some(&target.service),
                &target.path,
                "com.canonical.dbusmenu",
                "Event",
                Some(&params),
                None,
                gio::DBusCallFlags::NONE,
                ACTIVATE_TIMEOUT_MS,
                gio::Cancellable::NONE,
            );
        }
    });
}
