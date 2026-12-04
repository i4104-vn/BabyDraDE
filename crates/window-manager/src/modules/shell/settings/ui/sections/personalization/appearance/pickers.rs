use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;
use services::config::{load_lockscreen_config, save_lockscreen_config};
use services::i18n::trans;
use services::wallpaper::set_wallpaper;

use super::grid::populate_static_grid;
use super::pictures::{IMAGE_EXTENSIONS, set_avatar_from_path, set_picture_from_path};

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
        let filter = gtk4::FileFilter::new();
        filter.set_name(Some("Images (*.jpg, *.jpeg, *.png, *.webp)"));
        for ext in IMAGE_EXTENSIONS {
            filter.add_pattern(&format!("*.{ext}"));
        }
        let parent_win = btn.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
        #[allow(deprecated)]
        let dialog = gtk4::FileChooserNative::new(
            Some(&trans("settings.pick_wallpaper")),
            parent_win.as_ref(),
            gtk4::FileChooserAction::Open,
            Some("Select"),
            Some("Cancel"),
        );
        #[allow(deprecated)]
        dialog.add_filter(&filter);

        let preview_in = preview_p.clone();
        let flow_in = flow_p.clone();
        let lock_in = Rc::clone(&lock_p);
        #[allow(deprecated)]
        dialog.connect_response(move |dlg, resp| {
            if resp == gtk4::ResponseType::Accept {
                if let Some(path) = dlg.file().and_then(|f| f.path()) {
                    if lock_in.get() {
                        let mut cfg = load_lockscreen_config();
                        cfg.background = path.to_string_lossy().to_string();
                        let _ = save_lockscreen_config(&cfg);
                        set_picture_from_path(&preview_in, Some(&path));
                    } else if let Ok(applied) = set_wallpaper(&path) {
                        set_picture_from_path(&preview_in, Some(&applied));
                        populate_static_grid(&flow_in, &preview_in, &lock_in);
                    }
                }
            }
            dlg.destroy();
        });
        #[allow(deprecated)]
        dialog.show();
    });
}

pub(super) fn connect_avatar_button(btn: &gtk4::Button, avatar: &gtk4::Picture) {
    let avatar_pic_c = avatar.clone();
    btn.connect_clicked(move |btn| {
        let filter = gtk4::FileFilter::new();
        filter.set_name(Some("Images (*.jpg, *.jpeg, *.png, *.webp)"));
        for ext in IMAGE_EXTENSIONS {
            filter.add_pattern(&format!("*.{ext}"));
        }
        let parent_win = btn.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
        #[allow(deprecated)]
        let dialog = gtk4::FileChooserNative::new(
            Some("Select Avatar"),
            parent_win.as_ref(),
            gtk4::FileChooserAction::Open,
            Some("Select"),
            Some("Cancel"),
        );
        #[allow(deprecated)]
        dialog.add_filter(&filter);

        let avatar_in = avatar_pic_c.clone();
        #[allow(deprecated)]
        dialog.connect_response(move |dlg, resp| {
            if resp == gtk4::ResponseType::Accept {
                if let Some(path) = dlg.file().and_then(|f| f.path()) {
                    let mut cfg = load_lockscreen_config();
                    cfg.avatar = path.to_string_lossy().to_string();
                    let _ = save_lockscreen_config(&cfg);
                    set_avatar_from_path(&avatar_in, &cfg.avatar);
                }
            }
            dlg.destroy();
        });
        #[allow(deprecated)]
        dialog.show();
    });
}
