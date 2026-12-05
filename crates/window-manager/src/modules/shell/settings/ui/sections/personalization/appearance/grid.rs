use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;
use services::config::{load_lockscreen_config, save_lockscreen_config};
use services::i18n::trans;
use services::wallpaper::set_wallpaper;

use super::pictures::{build_cover_thumbnail, list_static_wallpapers, set_picture_from_path};

pub(super) fn build_dropdown_field(
    label_key: &str,
    items: &[String],
    selected: Option<&str>,
) -> (gtk4::Box, gtk4::DropDown) {
    let col = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    let lbl = gtk4::Label::new(Some(&trans(label_key)));
    lbl.add_css_class("settings-field-title");
    lbl.set_halign(gtk4::Align::Start);
    col.append(&lbl);

    let strs: Vec<&str> = items.iter().map(String::as_str).collect();
    let model = gtk4::StringList::new(&strs);
    let dropdown = gtk4::DropDown::new(Some(model), Option::<gtk4::Expression>::None);
    dropdown.add_css_class("settings-dropdown");
    dropdown.set_cursor_from_name(Some("pointer"));
    if let Some(sel) = selected {
        if let Some(pos) = items.iter().position(|item| item == sel) {
            dropdown.set_selected(pos as u32);
        }
    }
    col.append(&dropdown);
    (col, dropdown)
}

pub(super) fn populate_static_grid(
    flow: &gtk4::FlowBox,
    preview_pic: &gtk4::Picture,
    target_is_lock: &Rc<Cell<bool>>,
) {
    while let Some(child) = flow.first_child() {
        flow.remove(&child);
    }

    for path in list_static_wallpapers() {
        let btn = gtk4::Button::new();
        btn.add_css_class("wallpaper-thumb-card");
        btn.set_cursor_from_name(Some("pointer"));
        btn.set_size_request(-1, 96);
        btn.set_valign(gtk4::Align::Start);
        btn.set_vexpand(false);
        btn.set_overflow(gtk4::Overflow::Hidden);

        let pic = build_cover_thumbnail(&path, 176, 100);
        btn.set_child(Some(&pic));

        let preview_c = preview_pic.clone();
        let lock_flag = Rc::clone(target_is_lock);
        btn.connect_clicked(move |_| {
            if lock_flag.get() {
                let mut cfg = load_lockscreen_config();
                cfg.background = path.to_string_lossy().to_string();
                let _ = save_lockscreen_config(&cfg);
                set_picture_from_path(&preview_c, Some(&path));
            } else if let Ok(applied) = set_wallpaper(&path) {
                set_picture_from_path(&preview_c, Some(&applied));
            }
        });

        flow.insert(&btn, -1);
    }
}
