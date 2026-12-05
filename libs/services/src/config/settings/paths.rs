<<<<<<< HEAD
use std::path::PathBuf;
=======
use std::path::{Path, PathBuf};
>>>>>>> refs/remotes/origin/main

pub fn get_home_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home);
        }
    }
    gio::glib::home_dir()
}

<<<<<<< HEAD
=======
pub fn get_babydra_dir_for_home(home: &Path) -> PathBuf {
    home.join(".babydra")
}

>>>>>>> refs/remotes/origin/main
pub fn get_babydra_dir() -> PathBuf {
    get_babydra_dir_for_home(&get_home_dir())
}

pub fn get_conf_path_for_home(home: &Path) -> PathBuf {
    get_babydra_dir_for_home(home).join("babydra.conf")
}

pub fn get_conf_path() -> PathBuf {
    get_conf_path_for_home(&get_home_dir())
}

pub fn get_config_dir_for_home(home: &Path) -> PathBuf {
    get_babydra_dir_for_home(home).join("configs")
}

pub fn get_config_dir() -> PathBuf {
    get_config_dir_for_home(&get_home_dir())
}

pub fn get_display_config_path_for_home(home: &Path) -> PathBuf {
    get_config_dir_for_home(home).join("display.toml")
}

pub fn get_display_config_path() -> PathBuf {
    get_display_config_path_for_home(&get_home_dir())
}

pub fn get_desktop_config_path() -> PathBuf {
    get_config_dir().join("desktop.toml")
}

<<<<<<< HEAD
=======
pub fn get_lockscreen_config_path_for_home(home: &Path) -> PathBuf {
    get_config_dir_for_home(home).join("lockscreen.toml")
}

>>>>>>> refs/remotes/origin/main
pub fn get_lockscreen_config_path() -> PathBuf {
    get_lockscreen_config_path_for_home(&get_home_dir())
}

pub fn get_clipboard_config_path() -> PathBuf {
    get_config_dir().join("clipboard.toml")
}

pub fn get_blur_config_path() -> PathBuf {
    get_config_dir().join("blur.toml")
}

pub fn get_cursor_config_path() -> PathBuf {
    get_config_dir().join("cursor.toml")
}

pub fn get_input_config_path() -> PathBuf {
    get_config_dir().join("input.toml")
}

pub fn get_wallpaper_dir() -> PathBuf {
    get_babydra_dir().join("wallpaper")
}

pub fn get_logs_dir() -> PathBuf {
    get_babydra_dir().join("logs")
}

pub fn get_cursor_dir() -> PathBuf {
    get_babydra_dir().join("cursor")
}

pub fn get_keymap_path() -> PathBuf {
    get_config_dir().join("keymap.toml")
}

pub fn get_legacy_keymap_path() -> PathBuf {
    get_babydra_dir().join("keymap.toml")
}
