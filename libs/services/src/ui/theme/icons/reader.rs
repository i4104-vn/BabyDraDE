use std::path::PathBuf;

use crate::theme::cursor::reader::valid_theme_name;
use crate::theme::list_themes;

pub fn list_available_icon_themes() -> Vec<String> {
    list_themes(get_icon_search_paths(), |path| {
        path.join("index.theme").is_file()
    })
}

pub fn find_icon_theme_path(name: &str) -> Option<PathBuf> {
    if !valid_theme_name(name) {
        return None;
    }
    let search_paths = get_icon_search_paths();
    for base in search_paths {
        let candidate = base.join(name);
        if candidate.join("index.theme").is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn get_icon_search_paths() -> Vec<PathBuf> {
    let mut paths = vec![
        PathBuf::from("/usr/share/icons"),
        PathBuf::from("/usr/local/share/icons"),
    ];

    if let Ok(home) = std::env::var("HOME") {
        let home_p = PathBuf::from(home);
        paths.push(home_p.join(".icons"));
        paths.push(home_p.join(".local/share/icons"));
    }

    paths
}
