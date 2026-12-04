use gtk4::glib;
use gtk4::prelude::*;
use gtk4::PositionType;
use services::system::{
    activate_dbus_menu_item, fetch_dbus_menu_with_prepared_submenus, DbusMenuItem,
};
use services::tray::{activate_item, TrayItem};
use std::sync::mpsc;
use std::time::Duration;
use ui_kit::overlay::context_menu::ContextMenu;

pub(super) struct ClickContext {
    pub x: i32,
    pub y: i32,
    pub button_num: u32,
}

/// Shows the item's D-Bus menu, falling back to activating the item when unavailable.
pub(super) fn show_menu(item: &TrayItem, button: &gtk4::Button, click: ClickContext) {
    let service = item.service.clone();
    let path = item.menu_path.clone();
    let fallback_item = item.clone();
    let button = button.clone();

    let (tx, rx) = mpsc::channel();
    let fetch_service = service.clone();
    let fetch_path = path.clone();
    std::thread::spawn(move || {
        let _ = tx.send(fetch_dbus_menu_with_prepared_submenus(
            &fetch_service,
            &fetch_path,
        ));
    });

    glib::timeout_add_local(Duration::from_millis(20), move || match rx.try_recv() {
        Ok(Some(items)) if !items.is_empty() => {
            let menu = ContextMenu::new(&button).with_position(PositionType::Bottom);
            menu.widget().set_halign(gtk4::Align::End);
            present(populate(menu, &items, &service, &path));
            glib::ControlFlow::Break
        }
        Ok(_) => {
            activate_item(&fallback_item, click.x, click.y, click.button_num);
            glib::ControlFlow::Break
        }
        Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(mpsc::TryRecvError::Disconnected) => {
            activate_item(&fallback_item, click.x, click.y, click.button_num);
            glib::ControlFlow::Break
        }
    });
}

fn present(menu: ContextMenu) {
    menu.popup();
}

/// Attaches a click gesture that routes tray items to their menu or activation handler.
pub(super) fn attach_tray_click_gesture(
    btn: &gtk4::Button,
    item: &TrayItem,
    window: &gtk4::ApplicationWindow,
) {
    let item = item.clone();
    let btn_c = btn.clone();
    let win_c = window.clone();

    let gesture = gtk4::GestureClick::new();
    gesture.set_button(0);

    gesture.connect_pressed(move |g, _, click_x, click_y| {
        let button_num = g.current_button();
        if button_num == 0 {
            return;
        }

        let root_win = btn_c.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
        let (window_x, window_y) = if let Some(ref r) = root_win {
            btn_c
                .translate_coordinates(r, click_x, click_y)
                .unwrap_or((click_x, click_y))
        } else {
            btn_c
                .translate_coordinates(&win_c, click_x, click_y)
                .unwrap_or((click_x, click_y))
        };
        let x = window_x as i32 + crate::PANEL_MARGIN_X;
        let y = window_y as i32 + crate::PANEL_MARGIN_Y;

        let click = ClickContext { x, y, button_num };
        if !item.menu_path.is_empty() && button_num != 2 {
            show_menu(&item, &btn_c, click);
        } else {
            activate_item(&item, click.x, click.y, click.button_num);
        }
    });

    btn.add_controller(gesture);
}

fn populate(
    mut menu: ContextMenu,
    items: &[DbusMenuItem],
    service: &str,
    menu_path: &str,
) -> ContextMenu {
    for item in items {
        if !item.visible {
            continue;
        }
        if item.is_separator {
            menu = menu.separator();
            continue;
        }

        if item.has_submenu || !item.children.is_empty() {
            let children = item.children.clone();
            let service = service.to_string();
            let menu_path = menu_path.to_string();
            menu = menu.submenu(&item.label, None, move |submenu| {
                populate(submenu, &children, &service, &menu_path)
            });
        } else {
            let service = service.to_string();
            let menu_path = menu_path.to_string();
            let id = item.id;
            menu = menu.item_sensitive(&item.label, "", item.enabled, move || {
                activate_dbus_menu_item(&service, &menu_path, id);
            });
        }
    }
    menu
}
