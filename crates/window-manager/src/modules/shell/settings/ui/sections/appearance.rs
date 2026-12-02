use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk4::prelude::*;
use services::config::{load_lockscreen_config, save_lockscreen_config};
use services::i18n::trans;
use services::ui::theme::{
    list_available_cursor_themes, list_available_icon_themes, read_active_cursor_theme,
};
use services::wallpaper::{get_default_wallpaper_bytes, get_wallpaper, get_wallpaper_dir, set_wallpaper};

const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp"];

fn is_image_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| IMAGE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

fn list_static_wallpapers() -> Vec<PathBuf> {
    let dir = get_wallpaper_dir();
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if is_image_file(&path) {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn set_picture_from_path(pic: &gtk4::Picture, path: Option<&Path>) {
    if let Some(p) = path.filter(|p| p.exists()) {
        pic.set_file(Some(&gio::File::for_path(p)));
        return;
    }
    let cursor = std::io::Cursor::new(get_default_wallpaper_bytes());
    if let Ok(pixbuf) = gtk4::gdk_pixbuf::Pixbuf::from_read(cursor) {
        let tex = gtk4::gdk::Texture::for_pixbuf(&pixbuf);
        pic.set_paintable(Some(&tex));
    }
}

fn set_avatar_from_path(pic: &gtk4::Picture, path: &str) {
    let p = Path::new(path);
    if !path.is_empty() && p.exists() {
        pic.set_file(Some(&gio::File::for_path(p)));
    } else {
        let logo = ui_kit::get_logo_png(42);
        if let Some(paintable) = logo.paintable() {
            pic.set_paintable(Some(&paintable));
        }
    }
}

fn build_dropdown_field(label_key: &str, items: &[String], selected: Option<&str>) -> (gtk4::Box, gtk4::DropDown) {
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

fn build_cover_thumbnail(path: &Path, target_w: i32, target_h: i32) -> gtk4::Picture {
    if let Ok(src) = gtk4::gdk_pixbuf::Pixbuf::from_file(path) {
        let sw = src.width() as f64;
        let sh = src.height() as f64;
        if sw > 0.0 && sh > 0.0 {
            let scale = (target_w as f64 / sw).max(target_h as f64 / sh);
            let scaled_w = (sw * scale).round().max(target_w as f64) as i32;
            let scaled_h = (sh * scale).round().max(target_h as f64) as i32;
            if let Some(scaled) =
                src.scale_simple(scaled_w, scaled_h, gtk4::gdk_pixbuf::InterpType::Bilinear)
            {
                let x = ((scaled_w - target_w) / 2).max(0);
                let y = ((scaled_h - target_h) / 2).max(0);
                let cropped = scaled.new_subpixbuf(x, y, target_w, target_h);
                let tex = gtk4::gdk::Texture::for_pixbuf(&cropped);
                return gtk4::Picture::for_paintable(&tex);
            }
        }
    }
    gtk4::Picture::for_file(&gio::File::for_path(path))
}

fn populate_static_grid(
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

pub(crate) fn build_appearance() -> gtk4::Widget {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    main_box.set_hexpand(true);
    main_box.set_vexpand(true);
    main_box.set_valign(gtk4::Align::Fill);

    let page_title = gtk4::Label::new(Some(&trans("settings.appearance_title")));
    page_title.add_css_class("settings-page-title");
    page_title.set_halign(gtk4::Align::Start);
    page_title.set_margin_bottom(4);
    main_box.append(&page_title);

    let dashboard = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    dashboard.add_css_class("glass-panel");
    dashboard.set_hexpand(true);
    dashboard.set_vexpand(true);

    let top_grid = gtk4::Grid::new();
    top_grid.set_hexpand(true);
    top_grid.set_column_spacing(20);
    top_grid.set_row_spacing(16);
    top_grid.set_column_homogeneous(true);

    let preview_overlay = gtk4::Overlay::new();
    preview_overlay.set_hexpand(true);
    preview_overlay.add_css_class("wallpaper-preview-overlay");
    preview_overlay.set_size_request(-1, 160);

    let preview_pic = gtk4::Picture::new();
    preview_pic.set_size_request(-1, 160);
    preview_pic.add_css_class("wallpaper-preview-picture");
    let desktop_wp = get_wallpaper();
    set_picture_from_path(&preview_pic, desktop_wp.as_deref());
    preview_overlay.set_child(Some(&preview_pic));

    let target_is_lock = Rc::new(Cell::new(false));
    let target_items = [
        trans("settings.target_desktop"),
        trans("settings.target_lock"),
    ];
    let target_strs: Vec<&str> = target_items.iter().map(String::as_str).collect();
    let target_dropdown = gtk4::DropDown::new(
        Some(gtk4::StringList::new(&target_strs)),
        Option::<gtk4::Expression>::None,
    );
    target_dropdown.add_css_class("wallpaper-target-dropdown");
    target_dropdown.set_cursor_from_name(Some("pointer"));
    target_dropdown.set_halign(gtk4::Align::Start);
    target_dropdown.set_valign(gtk4::Align::Start);
    target_dropdown.set_margin_start(10);
    target_dropdown.set_margin_top(10);
    preview_overlay.add_overlay(&target_dropdown);

    let badge = gtk4::Label::new(Some("IMAGE"));
    badge.add_css_class("wallpaper-badge");
    badge.add_css_class("wallpaper-preview-badge");
    badge.set_halign(gtk4::Align::Start);
    badge.set_valign(gtk4::Align::End);
    badge.set_margin_start(10);
    badge.set_margin_bottom(10);
    preview_overlay.add_overlay(&badge);

    let actions_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    actions_box.set_valign(gtk4::Align::End);
    actions_box.set_halign(gtk4::Align::End);
    actions_box.set_margin_end(10);
    actions_box.set_margin_bottom(10);

    let pick_btn = gtk4::Button::new();
    pick_btn.add_css_class("wallpaper-action-btn");
    pick_btn.set_cursor_from_name(Some("pointer"));
    pick_btn.set_size_request(38, 38);
    pick_btn.set_child(Some(&ui_kit::get_icon("plus", 18)));
    actions_box.append(&pick_btn);

    let theme_btn = gtk4::Button::new();
    theme_btn.add_css_class("wallpaper-action-btn");
    theme_btn.set_cursor_from_name(Some("pointer"));
    theme_btn.set_size_request(38, 38);
    let theme_icon_name = if ui_kit::is_dark_mode() {
        "dark-mode"
    } else {
        "brightness"
    };
    theme_btn.set_child(Some(&ui_kit::get_icon(theme_icon_name, 18)));
    actions_box.append(&theme_btn);
    preview_overlay.add_overlay(&actions_box);

    let avatar_pic = gtk4::Picture::new();
    avatar_pic.set_size_request(42, 42);
    avatar_pic.add_css_class("avatar-preview-picture");
    let lock_cfg = load_lockscreen_config();
    set_avatar_from_path(&avatar_pic, &lock_cfg.avatar);

    let avatar_btn = gtk4::Button::new();
    avatar_btn.set_child(Some(&avatar_pic));
    avatar_btn.set_size_request(42, 42);
    avatar_btn.add_css_class("avatar-action-btn");
    avatar_btn.set_cursor_from_name(Some("pointer"));
    avatar_btn.set_halign(gtk4::Align::End);
    avatar_btn.set_valign(gtk4::Align::Start);
    avatar_btn.set_margin_end(10);
    avatar_btn.set_margin_top(10);
    preview_overlay.add_overlay(&avatar_btn);

    top_grid.attach(&preview_overlay, 0, 0, 1, 1);

    let theme_grid = gtk4::Grid::new();
    theme_grid.set_hexpand(true);
    theme_grid.set_column_spacing(16);
    theme_grid.set_row_spacing(28);
    theme_grid.set_column_homogeneous(true);
    theme_grid.set_valign(gtk4::Align::Center);

    let gtk_themes = vec!["Default".to_string()];
    let (gtk_col, _) = build_dropdown_field("settings.gtk_theme", &gtk_themes, Some("Default"));
    theme_grid.attach(&gtk_col, 0, 0, 1, 1);

    let mut icon_themes = list_available_icon_themes();
    if icon_themes.is_empty() {
        icon_themes.push("Adwaita".to_string());
    }
    let (icon_col, _) = build_dropdown_field("settings.icon_theme", &icon_themes, None);
    theme_grid.attach(&icon_col, 1, 0, 1, 1);

    let active_cursor = read_active_cursor_theme();
    let cursor_sizes = vec!["24".to_string(), "32".to_string(), "48".to_string()];
    let active_size = active_cursor.size.to_string();
    let (size_col, _) =
        build_dropdown_field("settings.cursor_size", &cursor_sizes, Some(&active_size));
    theme_grid.attach(&size_col, 0, 1, 1, 1);

    let mut cursor_themes = list_available_cursor_themes();
    if cursor_themes.is_empty() {
        cursor_themes.push(active_cursor.name.clone());
    }
    let (cursor_col, _) = build_dropdown_field(
        "settings.cursor_theme",
        &cursor_themes,
        Some(&active_cursor.name),
    );
    theme_grid.attach(&cursor_col, 1, 1, 1, 1);

    top_grid.attach(&theme_grid, 1, 0, 1, 1);
    dashboard.append(&top_grid);

    let sep = gtk4::Separator::new(gtk4::Orientation::Horizontal);
    sep.add_css_class("profile-separator");
    dashboard.append(&sep);

    let quick_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    let quick_lbl = gtk4::Label::new(Some(&trans("settings.quick_select")));
    quick_lbl.add_css_class("settings-row-title");
    quick_lbl.set_halign(gtk4::Align::Start);
    quick_lbl.set_hexpand(true);
    quick_header.append(&quick_lbl);

    let mode_items = [
        trans("settings.wallpaper_mode_static"),
        trans("settings.wallpaper_mode_live"),
    ];
    let mode_strs: Vec<&str> = mode_items.iter().map(String::as_str).collect();
    let mode_dropdown = gtk4::DropDown::new(
        Some(gtk4::StringList::new(&mode_strs)),
        Option::<gtk4::Expression>::None,
    );
    mode_dropdown.add_css_class("wallpaper-target-dropdown");
    mode_dropdown.set_cursor_from_name(Some("pointer"));
    quick_header.append(&mode_dropdown);
    dashboard.append(&quick_header);

    let mode_stack = gtk4::Stack::new();
    mode_stack.set_vexpand(true);
    mode_stack.set_transition_type(gtk4::StackTransitionType::Crossfade);

    let flow = gtk4::FlowBox::new();
    flow.set_valign(gtk4::Align::Start);
    flow.set_min_children_per_line(4);
    flow.set_max_children_per_line(4);
    flow.set_column_spacing(12);
    flow.set_row_spacing(12);
    flow.set_homogeneous(true);
    flow.set_selection_mode(gtk4::SelectionMode::None);

    let grid_scroll = gtk4::ScrolledWindow::new();
    grid_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    grid_scroll.set_vexpand(true);
    grid_scroll.set_child(Some(&flow));
    mode_stack.add_named(&grid_scroll, Some("static"));

    let live_placeholder = gtk4::Label::new(Some("Live wallpaper support will be added soon."));
    live_placeholder.add_css_class("settings-row-desc");
    live_placeholder.set_valign(gtk4::Align::Center);
    live_placeholder.set_halign(gtk4::Align::Center);
    mode_stack.add_named(&live_placeholder, Some("live"));

    dashboard.append(&mode_stack);
    main_box.append(&dashboard);

    populate_static_grid(&flow, &preview_pic, &target_is_lock);

    let preview_t = preview_pic.clone();
    let lock_t = Rc::clone(&target_is_lock);
    target_dropdown.connect_selected_notify(move |dd| {
        let is_lock = dd.selected() == 1;
        lock_t.set(is_lock);
        if is_lock {
            let bg = load_lockscreen_config().background;
            let p = PathBuf::from(&bg);
            set_picture_from_path(&preview_t, (!bg.is_empty()).then_some(p.as_path()));
        } else {
            let wp = get_wallpaper();
            set_picture_from_path(&preview_t, wp.as_deref());
        }
    });

    let stack_m = mode_stack.clone();
    mode_dropdown.connect_selected_notify(move |dd| {
        stack_m.set_visible_child_name(if dd.selected() == 1 { "live" } else { "static" });
    });

    theme_btn.connect_clicked(|btn| {
        let next_dark = !ui_kit::is_dark_mode();
        ui_kit::set_dark_mode(next_dark);
        btn.set_child(Some(&ui_kit::get_icon(
            if next_dark { "dark-mode" } else { "brightness" },
            18,
        )));
    });

    let preview_p = preview_pic.clone();
    let flow_p = flow.clone();
    let lock_p = Rc::clone(&target_is_lock);
    pick_btn.connect_clicked(move |btn| {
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

    let avatar_pic_c = avatar_pic.clone();
    avatar_btn.connect_clicked(move |btn| {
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

    main_box.upcast()
}
