use super::grouping::same_app_windows;
use super::presentation::update_app_icon;
use super::window_list::{build_window_usage_box, window_row};
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::domain::topbar::ProcessUsage;
use common::protocol::ActiveWindowInfo;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Box, Button, Image, Orientation, Popover};
use std::sync::Arc;
use ui_kit::overlay::context_menu::{build_menu_button, create_footer_btn, menu_label, menu_row};

pub(super) fn open_window_row(
    window: &ActiveWindowInfo,
    label: &str,
    is_current: bool,
    usage: Option<ProcessUsage>,
    activate_popovers: &[Popover],
    empty_popover: &Popover,
    list: &Box,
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
    if is_current {
        let escaped = glib::markup_escape_text(label);
        title_label.set_markup(&format!("<b>{escaped}</b>"));
    }
    content.append(&title_label);
    let title_button = build_menu_button(content, false, true);
    title_button.set_hexpand(true);
    let activate_commands = commands.clone();
    let activate_popovers: Vec<Popover> = activate_popovers.to_vec();
    let activate_app_id = app_id.clone();
    let activate_title = title.clone();
    title_button.connect_clicked(move |_| {
        for popover in &activate_popovers {
            ui_kit::overlay::popdown_popover_animated(popover);
        }
        activate_commands.activate_window(&activate_app_id, &activate_title);
    });

    let usage_box = build_window_usage_box(usage);

    let row = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(2)
        .build();
    let close_button = create_footer_btn("close", "Close Window");
    {
        let close_row = row.clone();
        let close_list = list.clone();
        let close_empty_popover = empty_popover.clone();
        let close_app_id = app_id.clone();
        let close_title = title.clone();
        close_button.connect_clicked(move |_| {
            close_list.remove(&close_row);
            commands.close_window(&close_app_id, &close_title);
            if close_list.first_child().is_none() {
                ui_kit::overlay::popdown_popover_animated(&close_empty_popover);
            }
        });
    }
    row.append(&title_button);
    row.append(&usage_box);
    row.append(&close_button);
    row
}

pub(super) fn show_window_action_menu(
    anchor: &Button,
    info: &ActiveWindowInfo,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) {
    if info.is_empty() {
        return;
    }

    let app_windows = same_app_windows(info, &reader.windows());
    let multiple = app_windows.len() >= 2;

    let mut menu = ui_kit::overlay::context_menu::ContextMenu::new(anchor);
    if multiple {
        menu = menu.with_width(200);
        for window in &app_windows {
            let label = if window.title.trim().is_empty() {
                reader.app_display_name(window)
            } else {
                window.title.clone()
            };
            let is_current = window.app_id == info.app_id && window.title == info.title;
            let row_commands = commands.clone();
            let row_window = window.clone();
            menu = menu.custom_items(move |vbox, popover| {
                vbox.append(&window_row(
                    &row_window,
                    &label,
                    is_current,
                    popover,
                    row_commands,
                ));
            });
        }
        menu = menu.separator();
    }

    let new_app_id = info.app_id.clone();
    let new_title = info.title.clone();
    let new_pid = info.process_id;
    let new_commands = commands.clone();
    let close_app_id = info.app_id.clone();
    let close_title = info.title.clone();
    let close_commands = commands.clone();
    let close_all_app_id = info.app_id.clone();
    let close_all_commands = commands;

    let menu = menu
        .item("New Window", "plus", move || {
            new_commands.new_window(&new_app_id, &new_title, new_pid);
        })
        .item("Close Window", "close", move || {
            close_commands.close_window(&close_app_id, &close_title);
        })
        .destructive_item("Close All Windows", "close", move || {
            close_all_commands.close_all_windows(&close_all_app_id);
        });
    menu.popup();
}
