use crate::application::ports::DesktopPort;
use crate::domain::desktop::DesktopEntry;
use gtk4::gio;
use gtk4::gio::prelude::*;
use services::config::{desktop_layout, get_babydra_dir, load_lockscreen_config};
use services::desktop::{desktop_dir, fetch_desktop_entries};
use services::filedialog::open::open_target;
use services::wallpaper::{get_default_wallpaper_bytes, get_wallpaper, set_wallpaper};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Default)]
pub struct SystemDesktopAdapter;

impl DesktopPort for SystemDesktopAdapter {
    fn entries(&self) -> Vec<DesktopEntry> {
        fetch_desktop_entries()
            .into_iter()
            .map(|entry| DesktopEntry::new(entry.name, entry.path, entry.icon_name, entry.is_dir))
            .collect()
    }

    fn positions(&self) -> HashMap<String, (i32, i32)> {
        desktop_layout::get_all_positions()
    }

    fn cleanup_stale(&self, names: &[String]) {
        let names = names.iter().map(String::as_str).collect::<Vec<_>>();
        desktop_layout::cleanup_stale(&names);
    }

    fn clear_positions(&self) {
        desktop_layout::clear();
        desktop_layout::flush_if_dirty();
    }

    fn create_folder(&self) {
        let _ = std::fs::create_dir(unique_path("New Folder", ""));
    }

    fn create_document(&self) {
        let _ = std::fs::write(unique_path("New Document", ".txt"), "");
    }

    fn open_terminal(&self, directory: &Path) -> bool {
        Command::new("alacritty")
            .arg("--working-directory")
            .arg(directory)
            .spawn()
            .or_else(|_| {
                Command::new("foot")
                    .arg("--working-directory")
                    .arg(directory)
                    .spawn()
            })
            .is_ok()
    }

    fn open_terminal_on_desktop(&self) {
        let _ = self.open_terminal(&desktop_dir());
    }

    fn open_target(&self, path: &Path) {
        let _ = open_target(&path.to_string_lossy());
    }

    fn move_to_trash(&self, path: &Path) {
        let file = gio::File::for_path(path);
        let _ = file.trash(None::<&gio::Cancellable>);
    }

    fn wallpaper_path(&self) -> Option<PathBuf> {
        get_wallpaper()
    }

    fn lock_wallpaper_path(&self) -> Option<PathBuf> {
        configured_file(&load_lockscreen_config().background).or_else(|| self.wallpaper_path())
    }

    fn wallpaper_bytes(&self, path: Option<&Path>) -> Vec<u8> {
        path.and_then(|path| std::fs::read(path).ok())
            .unwrap_or_else(|| get_default_wallpaper_bytes().to_vec())
    }

    fn set_wallpaper(&self, path: &Path) -> Result<(), std::io::Error> {
        set_wallpaper(path).map(|_| ())
    }

    fn avatar_path(&self) -> Option<PathBuf> {
        if let Some(path) = configured_file(&load_lockscreen_config().avatar) {
            return Some(path);
        }
        let path = get_babydra_dir().join("avatar.png");
        path.exists().then_some(path)
    }
}

fn configured_file(value: &str) -> Option<PathBuf> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let path = PathBuf::from(value);
    path.is_file().then_some(path)
}

fn unique_path(stem: &str, suffix: &str) -> PathBuf {
    let desktop = desktop_dir();
    let mut target = desktop.join(format!("{stem}{suffix}"));
    let mut counter = 1;
    while target.exists() {
        counter += 1;
        target = desktop.join(format!("{stem} ({counter}){suffix}"));
    }
    target
}

#[cfg(test)]
mod tests {
    use super::configured_file;
    use std::path::PathBuf;

    #[test]
    fn configured_file_rejects_empty_and_missing_paths() {
        assert_eq!(configured_file(""), None);
        assert_eq!(configured_file("  "), None);
        assert_eq!(configured_file("/nonexistent/babydra-avatar.png"), None);
        assert_eq!(
            configured_file("/etc/passwd"),
            Some(PathBuf::from("/etc/passwd"))
        );
    }
}
