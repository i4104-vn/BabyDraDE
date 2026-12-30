use super::grouping::{
    format_ram_bytes, group_windows_by_app, should_group_windows, truncate_title, update_app_icon,
};
use super::menu::open_window_row;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::domain::topbar::ProcessUsage;
use common::constants::topbar::{APP_WINDOWS_POPOVER_TITLE_MAX_CHARS, LAYOUT_HOVER_GRACE};
use common::protocol::ActiveWindowInfo;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Box, Button, Image, Label, Orientation, Popover};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::overlay::context_menu::{build_menu_button, create_footer_btn, menu_label, menu_row};

pub(super) fn window_row(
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

pub(super) fn fill_windows_list(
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

struct SubmenuHoverState {
    row_hovered: bool,
    popover_hovered: bool,
    generation: u64,
}

fn schedule_submenu_hide(state: &Rc<RefCell<SubmenuHoverState>>, submenu: &Popover) {
    let generation = {
        let mut state = state.borrow_mut();
        state.generation = state.generation.wrapping_add(1);
        state.generation
    };
    let state = state.clone();
    let submenu = submenu.clone();
    glib::timeout_add_local_once(LAYOUT_HOVER_GRACE, move || {
        let state = state.borrow();
        if state.generation == generation && !state.row_hovered && !state.popover_hovered {
            ui_kit::overlay::popdown_popover_animated(&submenu);
        }
    });
}

fn attach_submenu_hover(row: &Button, submenu: &Popover, submenus: &Rc<RefCell<Vec<Popover>>>) {
    let state = Rc::new(RefCell::new(SubmenuHoverState {
        row_hovered: false,
        popover_hovered: false,
        generation: 0,
    }));

    {
        let state_enter = state.clone();
        let state_leave = state.clone();
        let submenu_enter = submenu.clone();
        let submenu_for_leave = submenu.clone();
        let submenus = submenus.clone();
        let motion = gtk4::EventControllerMotion::new();
        motion.connect_enter(move |_, _, _| {
            {
                let mut state = state_enter.borrow_mut();
                state.row_hovered = true;
                state.generation = state.generation.wrapping_add(1);
            }
            for popover in submenus.borrow().iter() {
                ui_kit::overlay::popdown_popover_animated(popover);
            }
            submenu_enter.popup();
        });
        motion.connect_leave(move |_| {
            state_leave.borrow_mut().row_hovered = false;
            schedule_submenu_hide(&state_leave, &submenu_for_leave);
        });
        row.add_controller(motion);
    }

    {
        let state_enter = state.clone();
        let state_leave = state.clone();
        let submenu_for_leave = submenu.clone();
        let motion = gtk4::EventControllerMotion::new();
        motion.connect_enter(move |_, _, _| {
            let mut state = state_enter.borrow_mut();
            state.popover_hovered = true;
            state.generation = state.generation.wrapping_add(1);
        });
        motion.connect_leave(move |_| {
            state_leave.borrow_mut().popover_hovered = false;
            schedule_submenu_hide(&state_leave, &submenu_for_leave);
        });
        submenu.add_controller(motion);
    }

    {
        let submenu = submenu.clone();
        let submenus = submenus.clone();
        row.connect_clicked(move |_| {
            for popover in submenus.borrow().iter() {
                ui_kit::overlay::popdown_popover_animated(popover);
            }
            submenu.popup();
        });
    }
}

fn build_app_row(
    representative: &ActiveWindowInfo,
    name: &str,
    is_current_app: bool,
    submenu: &Popover,
    submenus: &Rc<RefCell<Vec<Popover>>>,
) -> Button {
    let content = menu_row();
    let app_icon = Image::new();
    app_icon.set_valign(gtk4::Align::Center);
    update_app_icon(
        &app_icon,
        &representative.app_id,
        &representative.title,
        representative.process_id,
    );
    content.append(&app_icon);
    let name_label = menu_label(name);
    name_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    name_label.set_hexpand(true);
    if is_current_app {
        let escaped = glib::markup_escape_text(name);
        name_label.set_markup(&format!("<b>{escaped}</b>"));
    }
    content.append(&name_label);
    let chevron = Label::builder()
        .label("›")
        .css_classes(["app-window-chevron"])
        .build();
    chevron.set_valign(gtk4::Align::Center);
    content.append(&chevron);

    let row_button = build_menu_button(content, false, true);
    row_button.set_hexpand(true);
    row_button.set_tooltip_markup(Some(&glib::markup_escape_text(name)));
    attach_submenu_hover(&row_button, submenu, submenus);
    row_button
}

fn build_usage_metric(icon_name: &str, text: &str) -> Box {
    let metric = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(3)
        .valign(gtk4::Align::Center)
        .build();
    let icon = ui_kit::icons::get_icon(icon_name, 12);
    icon.set_valign(gtk4::Align::Center);
    let label = Label::new(Some(text));
    label.set_valign(gtk4::Align::Center);
    metric.append(&icon);
    metric.append(&label);
    metric
}

pub(super) fn build_window_usage_box(usage: Option<ProcessUsage>) -> Box {
    let usage_box = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(6)
        .css_classes(["app-window-usage"])
        .valign(gtk4::Align::Center)
        .build();
    let Some(usage) = usage else {
        usage_box.set_visible(false);
        return usage_box;
    };

    usage_box.append(&build_usage_metric(
        "activity",
        &format!("{:.0}%", usage.cpu_percent),
    ));
    usage_box.append(&build_usage_metric(
        "drive-harddisk",
        &format_ram_bytes(usage.ram_bytes),
    ));
    usage_box
}
