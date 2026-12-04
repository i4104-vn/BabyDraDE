use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use services::config::{load_autostart_config, save_autostart_config};
use services::i18n::trans;

use super::editor::reload_startup;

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
