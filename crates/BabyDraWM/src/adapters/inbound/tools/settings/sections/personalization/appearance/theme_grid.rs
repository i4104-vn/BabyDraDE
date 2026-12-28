use super::grid::build_dropdown_field;
use gtk4::prelude::*;
use services::ui::theme::{
    list_available_cursor_themes, list_available_icon_themes, read_active_cursor_theme,
    read_gtk_settings, set_gtk_icon_theme,
};

pub(super) fn build_theme_grid() -> gtk4::Grid {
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

    theme_grid
}
