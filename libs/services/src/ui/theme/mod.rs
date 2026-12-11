use std::fs;
use std::path::{Path, PathBuf};
pub mod cursor;
pub mod gtk;
pub mod icons;
pub mod model;
pub use cursor::{
    find_cursor_theme_path, list_available_cursor_themes, load_cursor_frames, load_cursor_icon,
    load_cursor_image, read_active_cursor_theme, read_default_index_theme, CursorFrame, CursorIcon,
    CursorImage, CursorThemeInfo,
};
pub use gtk::{
    find_gtk4_css_path, find_settings_ini_path, parse_settings_ini, read_gtk4_css,
    read_gtk_settings, set_gtk_icon_theme,
};
pub use icons::{find_icon_theme_path, get_icon_search_paths, list_available_icon_themes};
pub use model::{DesktopTheme, GtkThemeConfig};

pub(crate) fn list_themes(paths: Vec<PathBuf>, marker: impl Fn(&Path) -> bool) -> Vec<String> {
    let mut themes = Vec::new();
    for base in paths {
        let Ok(entries) = fs::read_dir(base) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !marker(&path) {
                continue;
            }
            if let Some(name) = path.file_name() {
                let name = name.to_string_lossy().into_owned();
                if !themes.contains(&name) {
                    themes.push(name);
                }
            }
        }
    }
    themes.sort();
    themes
}

#[derive(Debug, Clone, Default)]
pub struct GtkThemeReader;

impl GtkThemeReader {
    pub fn new() -> Self {
        Self
    }

    pub fn read(&self) -> GtkThemeConfig {
        read_gtk_settings()
    }

    pub fn read_cursor(&self) -> CursorThemeInfo {
        read_active_cursor_theme()
    }

    pub fn read_css(&self) -> Option<String> {
        read_gtk4_css()
    }
}
