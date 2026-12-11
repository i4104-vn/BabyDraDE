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

pub(super) fn parse_status_notifier_entry(entry: &str) -> Option<(String, String)> {
    let (service, rest) = entry.split_once('/')?;
    if service.is_empty() || rest.is_empty() {
        return None;
    }
    Some((service.to_string(), format!("/{rest}")))
}

pub(super) fn is_tray_menu_path(path: &str) -> bool {
    path.to_ascii_lowercase().contains("notificationitem")
}

pub(super) fn find_tray_menu_targets(
    conn: &gio::DBusConnection,
) -> std::collections::HashSet<(String, String)> {
    let mut targets = std::collections::HashSet::new();
    let params = gio::glib::Variant::from((
        "org.kde.StatusNotifierWatcher",
        "RegisteredStatusNotifierItems",
    ));
    let reply = match conn.call_sync(
        Some("org.kde.StatusNotifierWatcher"),
        "/StatusNotifierWatcher",
        "org.freedesktop.DBus.Properties",
        "Get",
        Some(&params),
        None,
        gio::DBusCallFlags::NONE,
        REGISTRAR_TIMEOUT_MS,
        gio::Cancellable::NONE,
    ) {
        Ok(reply) => reply,
        Err(_) => return targets,
    };
    let Some(items) = reply.child_value(0).get::<Vec<String>>() else {
        return targets;
    };
    for item in items {
        let Some((service, item_path)) = parse_status_notifier_entry(&item) else {
            continue;
        };
        let params = gio::glib::Variant::from(("org.kde.StatusNotifierItem", "Menu"));
        let Ok(reply) = conn.call_sync(
            Some(service.as_str()),
            item_path.as_str(),
            "org.freedesktop.DBus.Properties",
            "Get",
            Some(&params),
            None,
            gio::DBusCallFlags::NONE,
            REGISTRAR_TIMEOUT_MS,
            gio::Cancellable::NONE,
        ) else {
            continue;
        };
        if let Some(menu_path) = reply.child_value(0).get::<String>() {
            targets.insert((service, menu_path));
        }
    }
    targets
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

#[cfg(test)]
mod tests {
    use super::{is_tray_menu_path, parse_status_notifier_entry};

    #[test]
    fn status_notifier_entries_split_service_and_path() {
        assert_eq!(
            parse_status_notifier_entry(
                ":1.177/org/ayatana/NotificationItem/tray_icon_tray_app_main"
            ),
            Some((
                ":1.177".to_string(),
                "/org/ayatana/NotificationItem/tray_icon_tray_app_main".to_string()
            ))
        );
        assert_eq!(
            parse_status_notifier_entry("org.example.Tray/StatusNotifierItem"),
            Some((
                "org.example.Tray".to_string(),
                "/StatusNotifierItem".to_string()
            ))
        );
        assert_eq!(parse_status_notifier_entry("no-slash-here"), None);
        assert_eq!(parse_status_notifier_entry("/leading"), None);
    }

    #[test]
    fn tray_menu_paths_are_recognized() {
        assert!(is_tray_menu_path(
            "/org/ayatana/NotificationItem/tray_icon_tray_app_main/Menu"
        ));
        assert!(!is_tray_menu_path("/com/canonical/menu"));
        assert!(!is_tray_menu_path("/MenuBar"));
    }
}
