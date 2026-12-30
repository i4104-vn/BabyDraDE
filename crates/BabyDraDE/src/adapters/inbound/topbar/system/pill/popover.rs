use super::super::menu::show_window_action_menu;
use super::super::window_list::fill_windows_list;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use common::constants::topbar::APP_WINDOWS_POPOVER_TOGGLE_GUARD_MS;
use common::protocol::ActiveWindowInfo;
use gtk4::prelude::*;
use gtk4::{Box, Button, GestureClick, Orientation, Popover};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub(super) fn wire_windows_popover(
    button: &Button,
    current_app_info: &Rc<RefCell<ActiveWindowInfo>>,
    reader: &Arc<dyn TopbarReadPort>,
    commands: &Arc<dyn TopbarCommandPort>,
) {
    let windows_popover = Popover::builder()
        .css_classes(["app-windows-popover"])
        .has_arrow(false)
        .autohide(true)
        .position(gtk4::PositionType::Bottom)
        .halign(gtk4::Align::Start)
        .build();
    windows_popover.set_offset(-2, 8);
    windows_popover.set_parent(button);
    ui_kit::overlay::attach_popover_motion(&windows_popover);
    let windows_list = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(2)
        .css_classes(["app-windows-list"])
        .build();
    windows_popover.set_child(Some(&windows_list));

    let windows_submenus: Rc<RefCell<Vec<Popover>>> = Rc::new(RefCell::new(Vec::new()));
    let popover_closed_at: Rc<RefCell<Option<Instant>>> = Rc::new(RefCell::new(None));
    {
        let closed_at = popover_closed_at.clone();
        let submenus = windows_submenus.clone();
        windows_popover.connect_closed(move |_| {
            *closed_at.borrow_mut() = Some(Instant::now());
            for submenu in submenus.borrow().iter() {
                submenu.popdown();
            }
            submenus.borrow_mut().clear();
        });
    }

    let popover = windows_popover.clone();
    let list = windows_list;
    let submenus = windows_submenus;
    let closed_at = popover_closed_at;
    let info = current_app_info.clone();
    let reader_click = reader.clone();
    let commands_click = commands.clone();
    button.connect_clicked(move |_| {
        if popover.is_visible() && !ui_kit::overlay::is_popover_exiting(&popover) {
            ui_kit::overlay::popdown_popover_animated(&popover);
            return;
        }
        let guard_active = closed_at.borrow().is_some_and(|at| {
            at.elapsed() < Duration::from_millis(APP_WINDOWS_POPOVER_TOGGLE_GUARD_MS)
        });
        if guard_active {
            *closed_at.borrow_mut() = None;
            return;
        }
        ui_kit::overlay::context_menu::dismiss_all();
        let current = info.borrow().clone();
        fill_windows_list(
            &list,
            &popover,
            &submenus,
            &current,
            &reader_click,
            &commands_click,
        );
        popover.popup();
    });

    let button_ref = button.clone();
    let info_menu = current_app_info.clone();
    let reader_menu = reader.clone();
    let commands_menu = commands.clone();
    let context_click = GestureClick::new();
    context_click.set_button(3);
    context_click.connect_pressed(move |_, _, _, _| {
        ui_kit::overlay::popdown_popover_animated(&windows_popover);
        let info = info_menu.borrow().clone();
        show_window_action_menu(
            &button_ref,
            &info,
            reader_menu.clone(),
            commands_menu.clone(),
        );
    });
    button.add_controller(context_click);
}
