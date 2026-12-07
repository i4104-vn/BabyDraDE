use crate::domain::topbar::{MenuAction, MenuItem, TrayItem};
use services::system::dbus_menu::{
    activate_app_menu_item, fetch_app_menu, DbusMenuItem, MenuActionRef,
};
use services::system::fetch_dbus_menu_with_prepared_submenus;
use services::tray::{activate_item, get_tray_items, TrayItem as ServiceTrayItem};

fn map_menu_item(item: &DbusMenuItem) -> MenuItem {
    MenuItem {
        id: item.id,
        label: item.label.clone(),
        enabled: item.enabled,
        visible: item.visible,
        is_separator: item.is_separator,
        has_submenu: item.has_submenu,
        children: item.children.iter().map(map_menu_item).collect(),
        action: item.action.as_ref().map(|action| MenuAction {
            bus_name: action.bus_name.clone(),
            object_path: action.object_path.clone(),
        }),
    }
}

fn map_menu(items: Vec<DbusMenuItem>) -> Vec<MenuItem> {
    items.iter().map(map_menu_item).collect()
}

pub fn items() -> Vec<TrayItem> {
    get_tray_items()
        .into_iter()
        .map(|item| TrayItem {
            service: item.service,
            path: item.path,
            icon_name: item.icon_name,
            title: item.title,
            status: item.status,
            item_is_menu: item.item_is_menu,
            menu_path: item.menu_path,
        })
        .collect()
}

pub fn activate(item: &TrayItem, x: i32, y: i32, button: u32) {
    let item = ServiceTrayItem::new(
        item.service.clone(),
        item.path.clone(),
        item.icon_name.clone(),
        item.title.clone(),
        item.status.clone(),
        item.item_is_menu,
        item.menu_path.clone(),
    );
    activate_item(&item, x, y, button);
}

pub fn menu(service: &str, path: &str) -> Option<Vec<MenuItem>> {
    fetch_dbus_menu_with_prepared_submenus(service, path)
        .map(map_menu)
        .filter(|items| !items.is_empty())
}

pub fn app_menu(service: &str, path: &str) -> Option<Vec<MenuItem>> {
    fetch_app_menu(service, path).map(map_menu)
}

pub fn activate_app_menu(service: &str, path: &str, id: i32, action: Option<&MenuAction>) {
    let action = action.map(|action| MenuActionRef {
        bus_name: action.bus_name.clone(),
        object_path: action.object_path.clone(),
    });
    activate_app_menu_item(service, path, id, action);
}
