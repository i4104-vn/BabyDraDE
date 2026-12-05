use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use services::i18n::trans;
use services::system::env::{load_env_vars, save_env_vars, EnvVar};

fn create_env_row(
    var: &EnvVar,
    parent: &gtk4::Box,
    rows: &Rc<RefCell<Vec<(gtk4::Box, gtk4::Entry, gtk4::Entry)>>>,
) -> gtk4::Box {
    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    row.add_css_class("settings-card-row");

    let prefix = gtk4::Label::new(Some("env ="));
    prefix.add_css_class("settings-row-desc");

    let key_entry = gtk4::Entry::new();
    key_entry.set_text(&var.key);
    key_entry.set_placeholder_text(Some("VARIABLE"));
    key_entry.set_width_request(180);
    key_entry.add_css_class("sidebar-search-entry");

    let sep = gtk4::Label::new(Some("="));
    sep.add_css_class("settings-row-desc");

    let val_entry = gtk4::Entry::new();
    val_entry.set_text(&var.value);
    val_entry.set_placeholder_text(Some("Value"));
    val_entry.set_hexpand(true);
    val_entry.add_css_class("sidebar-search-entry");

    let delete_btn = gtk4::Button::new();
    delete_btn.add_css_class("icon-btn");
    delete_btn.add_css_class("circular");
    delete_btn.add_css_class("delete-btn");
    delete_btn.set_valign(gtk4::Align::Center);
    delete_btn.set_cursor_from_name(Some("pointer"));
    let del_icon = ui_kit::get_icon("edit-delete", 16);
    del_icon.set_pixel_size(16);
    delete_btn.set_child(Some(&del_icon));

    rows.borrow_mut()
        .push((row.clone(), key_entry.clone(), val_entry.clone()));

    let parent_c = parent.clone();
    let row_c = row.clone();
    let rows_c = Rc::clone(rows);
    delete_btn.connect_clicked(move |_| {
        parent_c.remove(&row_c);
        rows_c.borrow_mut().retain(|(r, _, _)| r != &row_c);
    });

    row.append(&prefix);
    row.append(&key_entry);
    row.append(&sep);
    row.append(&val_entry);
    row.append(&delete_btn);
    row
}

pub(crate) fn build_env() -> gtk4::Widget {
    let container = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    container.set_vexpand(true);
    container.set_valign(gtk4::Align::Fill);

    let header_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_box.set_margin_bottom(4);

    let title_label = gtk4::Label::new(Some(&trans("settings.env_title")));
    title_label.add_css_class("settings-page-title");
    title_label.set_halign(gtk4::Align::Start);
    title_label.set_hexpand(true);

    let add_btn = gtk4::Button::new();
    add_btn.add_css_class("icon-btn");
    add_btn.add_css_class("circular");
    add_btn.set_cursor_from_name(Some("pointer"));
    add_btn.set_valign(gtk4::Align::Center);
    add_btn.set_size_request(34, 34);
    let add_icon = ui_kit::get_icon("plus", 16);
    add_icon.set_pixel_size(16);
    add_btn.set_child(Some(&add_icon));
    add_btn.set_tooltip_text(Some(&trans("settings.startup_add_new")));

    let save_btn = gtk4::Button::with_label(&trans("settings.save_changes"));
    save_btn.add_css_class("suggested-action");
    save_btn.set_cursor_from_name(Some("pointer"));
    save_btn.set_valign(gtk4::Align::Center);

    header_box.append(&title_label);
    header_box.append(&add_btn);
    header_box.append(&save_btn);
    container.append(&header_box);

    let glass_card = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    glass_card.add_css_class("glass-panel");
    glass_card.set_vexpand(true);
    glass_card.set_valign(gtk4::Align::Fill);

    let list_card = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    let rows: Rc<RefCell<Vec<(gtk4::Box, gtk4::Entry, gtk4::Entry)>>> =
        Rc::new(RefCell::new(Vec::new()));

    for var in load_env_vars() {
        let row = create_env_row(&var, &list_card, &rows);
        list_card.append(&row);
    }

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_valign(gtk4::Align::Fill);
    scroll.set_child(Some(&list_card));

    glass_card.append(&scroll);
    container.append(&glass_card);

    let list_c = list_card.clone();
    let rows_c = Rc::clone(&rows);
    add_btn.connect_clicked(move |_| {
        let empty = EnvVar {
            key: String::new(),
            value: String::new(),
        };
        let row = create_env_row(&empty, &list_c, &rows_c);
        list_c.append(&row);
    });

    let rows_save = Rc::clone(&rows);
    save_btn.connect_clicked(move |_| {
        let vars: Vec<EnvVar> = rows_save
            .borrow()
            .iter()
            .filter_map(|(_, k, v)| {
                let key = k.text().trim().to_string();
                if key.is_empty() {
                    None
                } else {
                    Some(EnvVar {
                        key,
                        value: v.text().trim().to_string(),
                    })
                }
            })
            .collect();
        if let Err(err) = save_env_vars(&vars) {
            tracing::warn!("failed to save environment variables: {err}");
        }
    });

    container.upcast()
}
