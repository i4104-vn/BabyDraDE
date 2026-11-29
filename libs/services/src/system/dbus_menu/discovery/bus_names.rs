use super::paths::parse_registered_menu_entry;

pub(super) const LIST_NAMES_TIMEOUT_MS: i32 = 400;
const REGISTRAR_TIMEOUT_MS: i32 = 250;

pub(crate) fn list_bus_names(conn: &gio::DBusConnection, timeout_ms: i32) -> Vec<String> {
    let reply = match conn.call_sync(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "ListNames",
        None,
        None,
        gio::DBusCallFlags::NONE,
        timeout_ms,
        gio::Cancellable::NONE,
    ) {
        Ok(reply) => reply,
        Err(_) => return Vec::new(),
    };
    let names = reply.child_value(0);
    (0..names.n_children())
        .filter_map(|index| names.child_value(index).str().map(str::to_string))
        .collect()
}

pub(super) fn find_registered_appmenus(conn: &gio::DBusConnection) -> Vec<(String, String)> {
    let reply = match conn.call_sync(
        Some("com.canonical.AppMenu.Registrar"),
        "/com/canonical/AppMenu/Registrar",
        "com.canonical.AppMenu.Registrar",
        "GetMenus",
        None,
        None,
        gio::DBusCallFlags::NONE,
        REGISTRAR_TIMEOUT_MS,
        gio::Cancellable::NONE,
    ) {
        Ok(reply) => reply,
        Err(_) => return Vec::new(),
    };

    let menus = reply.child_value(0);
    if !menus.is_container() {
        return Vec::new();
    }
    (0..menus.n_children())
        .filter_map(|index| parse_registered_menu_entry(&menus.child_value(index)))
        .collect()
}
