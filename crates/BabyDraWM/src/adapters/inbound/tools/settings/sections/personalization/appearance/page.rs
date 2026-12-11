use super::grid::{build_dropdown_field, populate_static_grid};
use super::pickers::{connect_avatar_button, connect_pick_button};
use super::pictures::{set_avatar_from_path, set_picture_from_path};
use crate::adapters::inbound::tools::settings::ui;
use gtk4::prelude::*;
use services::config::load_lockscreen_config;
use services::i18n::trans;
use services::ui::theme::{
    list_available_cursor_themes, list_available_icon_themes, read_active_cursor_theme,
    read_gtk_settings, set_gtk_icon_theme,
};
use services::wallpaper::get_wallpaper;
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

pub(crate) fn build_appearance() -> gtk4::Widget {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    main_box.set_hexpand(true);
    main_box.set_vexpand(true);
    main_box.set_valign(gtk4::Align::Fill);

    let page_title = ui::page_title(&trans("settings.appearance_title"));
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
        icon_themes.push("Fluent-dark".to_string());
    }
    let current_icon_theme = read_gtk_settings().icon_theme;
    let (icon_col, icon_dropdown) = build_dropdown_field(
        "settings.icon_theme",
        &icon_themes,
        Some(&current_icon_theme),
    );
    let icon_themes_for_change = icon_themes.clone();
    icon_dropdown.connect_selected_notify(move |dropdown| {
        let Some(name) = icon_themes_for_change.get(dropdown.selected() as usize) else {
            return;
        };
        if set_gtk_icon_theme(name) {
            if let Some(settings) = gtk4::Settings::default() {
                settings.set_gtk_icon_theme_name(Some(name));
            }
        }
    });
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

    let flow = ui::card_grid(4, 4);
    let grid_scroll = ui::scroll_view(&flow);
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

    connect_pick_button(&pick_btn, &preview_pic, &flow, &target_is_lock);

    connect_avatar_button(&avatar_btn, &avatar_pic);

    main_box.upcast()
}
