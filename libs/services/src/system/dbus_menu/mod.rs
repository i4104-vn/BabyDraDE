mod fetch;
mod models;
mod parse;
pub use fetch::{activate_dbus_menu_item, fetch_dbus_menu, fetch_dbus_menu_with_prepared_submenus};
pub use models::{DbusMenuItem, MenuActionRef};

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
