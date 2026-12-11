use super::grid::populate_static_grid;
use super::pictures::{set_avatar_from_path, set_picture_from_path, IMAGE_EXTENSIONS};
use crate::adapters::inbound::tools::settings::ui;
use gtk4::prelude::*;
use services::config::{load_lockscreen_config, save_lockscreen_config};
use services::i18n::trans;
use services::wallpaper::set_wallpaper;
use std::cell::Cell;
use std::rc::Rc;

pub(super) fn connect_pick_button(
    btn: &gtk4::Button,
    preview: &gtk4::Picture,
    flow: &gtk4::FlowBox,
    target_is_lock: &Rc<Cell<bool>>,
) {
    let preview_p = preview.clone();
    let flow_p = flow.clone();
    let lock_p = Rc::clone(target_is_lock);
    btn.connect_clicked(move |btn| {
        let preview_in = preview_p.clone();
        let flow_in = flow_p.clone();
        let lock_in = Rc::clone(&lock_p);
        ui::pick_file(
            btn,
            &trans("settings.pick_wallpaper"),
            "Images (*.jpg, *.jpeg, *.png, *.webp)",
            IMAGE_EXTENSIONS.iter().map(|ext| format!("*.{ext}")),
            "Select",
            move |path| {
                if lock_in.get() {
                    let mut cfg = load_lockscreen_config();
                    cfg.background = path.to_string_lossy().to_string();
                    save_lockscreen_config(&cfg);
                    set_picture_from_path(&preview_in, Some(&path));
                } else if let Ok(applied) = set_wallpaper(&path) {
                    set_picture_from_path(&preview_in, Some(&applied));
                    populate_static_grid(&flow_in, &preview_in, &lock_in);
                }
            },
        );
    });
}

pub(super) fn connect_avatar_button(btn: &gtk4::Button, avatar: &gtk4::Picture) {
    let avatar_pic_c = avatar.clone();
    btn.connect_clicked(move |btn| {
        let avatar_in = avatar_pic_c.clone();
        ui::pick_file(
            btn,
            "Select Avatar",
            "Images (*.jpg, *.jpeg, *.png, *.webp)",
            IMAGE_EXTENSIONS.iter().map(|ext| format!("*.{ext}")),
            "Select",
            move |path| {
                let mut cfg = load_lockscreen_config();
                cfg.avatar = path.to_string_lossy().to_string();
                save_lockscreen_config(&cfg);
                set_avatar_from_path(&avatar_in, &cfg.avatar);
            },
        );
    });
}
