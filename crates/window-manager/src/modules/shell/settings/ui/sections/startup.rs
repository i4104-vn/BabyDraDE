use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use services::config::{load_autostart_config, save_autostart_config};
use services::i18n::trans;

fn extract_command_title(cmd: &str) -> String {
    let clean = cmd.trim();
    if clean.is_empty() {
        return "Command".to_string();
    }
    if let Some(rest) = clean.strip_prefix("export ") {
        if let Some((var, _)) = rest.split_once('=') {
            return format!("export {}", var.trim());
        }
        return "export".to_string();
    }
    let first_token = clean.split_whitespace().next().unwrap_or(clean);
    let bin_name = first_token
        .rsplit('/')
        .next()
        .unwrap_or(first_token)
        .trim_end_matches('&')
        .trim();
    if bin_name.is_empty() {
        clean.to_string()
    } else {
        bin_name.to_string()
    }
}

fn is_shell_command(cmd: &str) -> bool {
    let lower = cmd.trim().to_lowercase();
    lower.starts_with("export ")
        || lower.starts_with("dbus")
        || lower.contains("systemd")
        || lower.starts_with("sh ")
        || lower.starts_with("bash ")
        || lower.contains(".sh")
        || lower.contains("babydra-switcher")
        || lower.contains("babydra-desktop")
        || lower.contains("babydra-settings")
}

fn build_startup_card(
    index: usize,
    cmd: &str,
    on_edit: impl Fn(usize, String) + 'static,
    on_delete: impl Fn(usize) + 'static,
) -> gtk4::Overlay {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    card.add_css_class("settings-card");
    card.add_css_class("device-card");
    card.add_css_class("startup-card");
    card.set_hexpand(true);
    card.set_halign(gtk4::Align::Fill);
    card.set_size_request(-1, 130);

    let top_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    top_row.set_valign(gtk4::Align::Center);

    let icon_badge = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    icon_badge.add_css_class("blue-icon-badge-sm");
    icon_badge.set_valign(gtk4::Align::Center);
    icon_badge.set_halign(gtk4::Align::Start);

    let icon_widget: gtk4::Widget = if cmd.contains("babydra") || cmd.contains("fcitx") {
        let logo = ui_kit::get_logo_png(18);
        logo.set_valign(gtk4::Align::Center);
        logo.set_halign(gtk4::Align::Center);
        logo.set_vexpand(true);
        logo.upcast()
    } else {
        let icon = ui_kit::get_icon("folder-documents", 16);
        icon.set_pixel_size(16);
        icon.set_valign(gtk4::Align::Center);
        icon.set_halign(gtk4::Align::Center);
        icon.set_vexpand(true);
        icon.upcast()
    };
    icon_badge.append(&icon_widget);
    top_row.append(&icon_badge);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    top_row.append(&spacer);

    let actions_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    actions_box.set_valign(gtk4::Align::Center);

    let edit_btn = gtk4::Button::new();
    edit_btn.add_css_class("icon-btn");
    edit_btn.add_css_class("circular");
    edit_btn.set_valign(gtk4::Align::Center);
    edit_btn.set_cursor_from_name(Some("pointer"));
    edit_btn.set_tooltip_text(Some(&trans("settings.startup_edit")));
    let edit_icon = ui_kit::get_icon("edit", 15);
    edit_icon.set_pixel_size(15);
    edit_btn.set_child(Some(&edit_icon));

    let del_btn = gtk4::Button::new();
    del_btn.add_css_class("icon-btn");
    del_btn.add_css_class("circular");
    del_btn.add_css_class("delete-btn");
    del_btn.set_valign(gtk4::Align::Center);
    del_btn.set_cursor_from_name(Some("pointer"));
    del_btn.set_tooltip_text(Some(&trans("settings.startup_remove")));
    let del_icon = ui_kit::get_icon("edit-delete", 15);
    del_icon.set_pixel_size(15);
    del_btn.set_child(Some(&del_icon));

    actions_box.append(&edit_btn);
    actions_box.append(&del_btn);
    top_row.append(&actions_box);
    card.append(&top_row);

    let mid_spacer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    mid_spacer.set_vexpand(true);
    card.append(&mid_spacer);

    let title_lbl = gtk4::Label::new(Some(&extract_command_title(cmd)));
    title_lbl.add_css_class("settings-row-title");
    title_lbl.set_xalign(0.0);
    title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    card.append(&title_lbl);

    let bottom_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let cmd_lbl = gtk4::Label::new(Some(cmd));
    cmd_lbl.add_css_class("settings-row-desc");
    cmd_lbl.set_xalign(0.0);
    cmd_lbl.set_hexpand(true);
    cmd_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    bottom_row.append(&cmd_lbl);

    let is_cmd = is_shell_command(cmd);
    let badge_text = if is_cmd {
        trans("settings.startup_badge_cmd")
    } else {
        trans("settings.startup_badge_app")
    };
    let badge = gtk4::Label::new(Some(&badge_text));
    if is_cmd {
        badge.add_css_class("startup-badge-cmd");
    } else {
        badge.add_css_class("battery-badge-charging");
    }
    badge.set_valign(gtk4::Align::Center);
    bottom_row.append(&badge);
    card.append(&bottom_row);

    let cmd_owned = cmd.to_string();
    edit_btn.connect_clicked(move |_| on_edit(index, cmd_owned.clone()));
    del_btn.connect_clicked(move |_| on_delete(index));

    ui_kit::components::wrap_with_spotlight(&card, 16.0)
}

fn reload_startup(
    flow: &gtk4::FlowBox,
    editor_box: &gtk4::Box,
    cmd_entry: &gtk4::Entry,
    editing_index: &Rc<RefCell<Option<usize>>>,
) {
    while let Some(child) = flow.first_child() {
        flow.remove(&child);
    }

    let config = load_autostart_config();
    for (idx, cmd) in config.commands.iter().enumerate() {
        let flow_e = flow.clone();
        let editor_e = editor_box.clone();
        let entry_e = cmd_entry.clone();
        let edit_idx_e = Rc::clone(editing_index);

        let flow_d = flow.clone();
        let editor_d = editor_box.clone();
        let entry_d = cmd_entry.clone();
        let edit_idx_d = Rc::clone(editing_index);

        let card = build_startup_card(
            idx,
            cmd,
            move |i, current_cmd| {
                *edit_idx_e.borrow_mut() = Some(i);
                entry_e.set_text(&current_cmd);
                editor_e.set_visible(true);
                entry_e.grab_focus();
                let _ = &flow_e;
            },
            move |i| {
                let mut cfg = load_autostart_config();
                if i < cfg.commands.len() {
                    cfg.commands.remove(i);
                    save_autostart_config(&cfg);
                }
                reload_startup(&flow_d, &editor_d, &entry_d, &edit_idx_d);
            },
        );
        flow.insert(&card, -1);
    }
}

pub(crate) fn build_startup() -> gtk4::Widget {
    let container = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    container.set_vexpand(true);
    container.set_valign(gtk4::Align::Fill);

    let header_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_box.set_margin_bottom(4);

    let title_lbl = gtk4::Label::new(Some(&trans("settings.startup_title")));
    title_lbl.add_css_class("settings-page-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_hexpand(true);
    header_box.append(&title_lbl);

    let add_btn = gtk4::Button::new();
    add_btn.add_css_class("icon-btn");
    add_btn.add_css_class("circular");
    add_btn.set_cursor_from_name(Some("pointer"));
    add_btn.set_valign(gtk4::Align::Center);
    add_btn.set_size_request(34, 34);
    let add_icon = ui_kit::get_icon("plus", 16);
    add_icon.set_pixel_size(16);
    add_btn.set_child(Some(&add_icon));
    add_btn.set_tooltip_text(Some(&trans("settings.startup_add")));
    header_box.append(&add_btn);
    container.append(&header_box);

    let editor_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    editor_box.add_css_class("glass-panel");
    editor_box.set_visible(false);

    let cmd_entry = gtk4::Entry::new();
    cmd_entry.set_placeholder_text(Some(&trans("settings.startup_cmd_entry_placeholder")));
    cmd_entry.set_hexpand(true);
    cmd_entry.add_css_class("sidebar-search-entry");

    let save_btn = gtk4::Button::with_label(&trans("settings.startup_save"));
    save_btn.add_css_class("suggested-action");
    save_btn.set_cursor_from_name(Some("pointer"));

    let cancel_btn = gtk4::Button::with_label("Cancel");
    cancel_btn.set_cursor_from_name(Some("pointer"));

    editor_box.append(&cmd_entry);
    editor_box.append(&save_btn);
    editor_box.append(&cancel_btn);
    container.append(&editor_box);

    let flow = gtk4::FlowBox::new();
    flow.set_valign(gtk4::Align::Start);
    flow.set_min_children_per_line(1);
    flow.set_max_children_per_line(3);
    flow.set_column_spacing(12);
    flow.set_row_spacing(12);
    flow.set_homogeneous(true);
    flow.set_selection_mode(gtk4::SelectionMode::None);

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_child(Some(&flow));
    container.append(&scroll);

    let editing_index: Rc<RefCell<Option<usize>>> = Rc::new(RefCell::new(None));
    reload_startup(&flow, &editor_box, &cmd_entry, &editing_index);

    let editor_add = editor_box.clone();
    let entry_add = cmd_entry.clone();
    let idx_add = Rc::clone(&editing_index);
    add_btn.connect_clicked(move |_| {
        *idx_add.borrow_mut() = None;
        entry_add.set_text("");
        editor_add.set_visible(true);
        entry_add.grab_focus();
    });

    let editor_cancel = editor_box.clone();
    cancel_btn.connect_clicked(move |_| {
        editor_cancel.set_visible(false);
    });

    let editor_save = editor_box.clone();
    let entry_save = cmd_entry.clone();
    let idx_save = Rc::clone(&editing_index);
    let flow_save = flow.clone();
    save_btn.connect_clicked(move |_| {
        let text = entry_save.text().trim().to_string();
        if text.is_empty() {
            return;
        }
        let mut cfg = load_autostart_config();
        match *idx_save.borrow() {
            Some(i) if i < cfg.commands.len() => cfg.commands[i] = text,
            _ => cfg.commands.push(text),
        }
        save_autostart_config(&cfg);
        editor_save.set_visible(false);
        reload_startup(&flow_save, &editor_save, &entry_save, &idx_save);
    });

    container.upcast()
}
