use super::super::grouping::{group_windows_by_app, should_group_windows, truncate_title};
use super::super::menu::open_window_row;
use super::super::presentation::update_app_icon;
use super::submenu::build_app_row;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use common::constants::topbar::APP_WINDOWS_POPOVER_TITLE_MAX_CHARS;
use common::protocol::ActiveWindowInfo;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Box, Image, Orientation, Popover};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::overlay::context_menu::{build_menu_button, create_footer_btn, menu_label, menu_row};

pub(in crate::adapters::inbound::topbar::system) fn window_row(
    window: &ActiveWindowInfo,
    label: &str,
    is_current: bool,
    popover: &gtk4::Popover,
    commands: Arc<dyn TopbarCommandPort>,
) -> Box {
    let app_id = window.app_id.clone();
    let title = window.title.clone();

    let content = menu_row();
    let app_icon = Image::new();
    app_icon.set_valign(gtk4::Align::Center);
    update_app_icon(&app_icon, &window.app_id, &window.title, window.process_id);
    content.append(&app_icon);
    let title_label = menu_label(label);
    title_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    title_label.set_max_width_chars(18);
    if is_current {
        let escaped = glib::markup_escape_text(label);
        title_label.set_markup(&format!("<b>{escaped}</b>"));
    }
    content.append(&title_label);
    let title_button = build_menu_button(content, false, true);
    title_button.set_hexpand(true);
    let activate_commands = commands.clone();
    let activate_popover = popover.clone();
    let activate_app_id = app_id.clone();
    let activate_title = title.clone();
    title_button.connect_clicked(move |_| {
        ui_kit::overlay::popdown_popover_animated(&activate_popover);
        activate_commands.activate_window(&activate_app_id, &activate_title);
    });

    let close_button = create_footer_btn("close", "Close Window");
    let close_popover = popover.clone();
    close_button.connect_clicked(move |_| {
        ui_kit::overlay::popdown_popover_animated(&close_popover);
        commands.close_window(&app_id, &title);
    });

    let row = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(2)
        .build();
    row.append(&title_button);
    row.append(&close_button);
    row
}

pub(in crate::adapters::inbound::topbar::system) fn fill_windows_list(
    list: &Box,
    popover: &Popover,
    submenus: &Rc<RefCell<Vec<Popover>>>,
    current: &ActiveWindowInfo,
    reader: &Arc<dyn TopbarReadPort>,
    commands: &Arc<dyn TopbarCommandPort>,
) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    submenus.borrow_mut().clear();
    let windows = reader.windows();
    if windows.is_empty() {
        list.append(&menu_label("No open windows"));
        return;
    }
    if should_group_windows(windows.len()) {
        fill_app_groups(list, popover, submenus, current, &windows, reader, commands);
        return;
    }
    for window in &windows {
        let activate_popovers = [popover.clone()];
        let row = window_row_for_popover(
            window,
            current,
            &activate_popovers,
            popover,
            list,
            reader,
            commands,
        );
        list.append(&row);
    }
}

fn fill_app_groups(
    list: &Box,
    popover: &Popover,
    submenus: &Rc<RefCell<Vec<Popover>>>,
    current: &ActiveWindowInfo,
    windows: &[ActiveWindowInfo],
    reader: &Arc<dyn TopbarReadPort>,
    commands: &Arc<dyn TopbarCommandPort>,
) {
    for (representative, group_windows) in group_windows_by_app(windows) {
        let display_name = reader.app_display_name(&representative);
        let raw_name = if !display_name.trim().is_empty() {
            display_name
        } else if !representative.title.trim().is_empty() {
            representative.title.clone()
        } else {
            representative.app_id.clone()
        };
        let name = truncate_title(&raw_name, APP_WINDOWS_POPOVER_TITLE_MAX_CHARS);
        let is_current_app = group_windows
            .iter()
            .any(|window| window.app_id == current.app_id && window.title == current.title);

        let submenu = Popover::builder()
            .css_classes(["app-windows-submenu-popover"])
            .has_arrow(false)
            .autohide(false)
            .position(gtk4::PositionType::Right)
            .build();
        ui_kit::overlay::attach_popover_motion(&submenu);
        let submenu_list = Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(2)
            .css_classes(["app-windows-list"])
            .build();
        submenu.set_child(Some(&submenu_list));
        for window in &group_windows {
            let activate_popovers = vec![popover.clone(), submenu.clone()];
            let row = window_row_for_popover(
                window,
                current,
                &activate_popovers,
                &submenu,
                &submenu_list,
                reader,
                commands,
            );
            submenu_list.append(&row);
        }

        let app_row = build_app_row(&representative, &name, is_current_app, &submenu, submenus);
        submenu.set_parent(&app_row);
        submenus.borrow_mut().push(submenu);
        list.append(&app_row);
    }
}

fn window_row_for_popover(
    window: &ActiveWindowInfo,
    current: &ActiveWindowInfo,
    activate_popovers: &[Popover],
    empty_popover: &Popover,
    list: &Box,
    reader: &Arc<dyn TopbarReadPort>,
    commands: &Arc<dyn TopbarCommandPort>,
) -> Box {
    let is_current = window.app_id == current.app_id && window.title == current.title;
    let raw_label = if window.title.trim().is_empty() {
        reader.app_display_name(window)
    } else {
        window.title.clone()
    };
    let label = truncate_title(&raw_label, APP_WINDOWS_POPOVER_TITLE_MAX_CHARS);
    let usage = window.process_id.and_then(|pid| reader.process_usage(pid));
    open_window_row(
        window,
        &label,
        is_current,
        usage,
        activate_popovers,
        empty_popover,
        list,
        commands.clone(),
    )
}
