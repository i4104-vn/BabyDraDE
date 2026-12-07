use common::constants::greeter::GREETER_PASSWD_PATH;
use services::config::{
    get_babydra_dir, get_conf_path_for_home, get_display_config_path_for_home,
    get_lockscreen_config_path_for_home, load_babydra_config_from, load_lockscreen_config_from,
    models::LockscreenConfig,
};
use std::path::PathBuf;

pub(crate) fn get_last_user() -> Option<String> {
    let path = get_babydra_dir().join("last_user");
    std::fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(crate) fn save_last_user(user: &str) {
    let config_dir = get_babydra_dir();
    if std::fs::create_dir_all(&config_dir).is_ok() {
        let _ = std::fs::write(config_dir.join("last_user"), user);
    }
}

pub(crate) fn home_for_user(user: &str) -> Option<PathBuf> {
    if !valid_username(user) {
        return None;
    }
    let passwd = std::fs::read_to_string(GREETER_PASSWD_PATH).ok()?;
    user_home(user, &passwd)
}

pub(crate) fn display_config_path_for_user(user: &str) -> Option<PathBuf> {
    home_for_user(user).map(|home| get_display_config_path_for_home(&home))
}

pub(crate) fn lock_wallpaper_for_user(user: &str) -> Option<PathBuf> {
    let lockscreen = load_lockscreen_config_for_user(user);
    existing_file(&lockscreen.background).or_else(|| desktop_wallpaper_for_user(user))
}

pub(crate) fn avatar_for_user(user: &str) -> Option<PathBuf> {
    existing_file(&load_lockscreen_config_for_user(user).avatar)
}

fn load_lockscreen_config_for_user(user: &str) -> LockscreenConfig {
    home_for_user(user)
        .map(|home| load_lockscreen_config_from(&get_lockscreen_config_path_for_home(&home)))
        .unwrap_or_default()
}

fn desktop_wallpaper_for_user(user: &str) -> Option<PathBuf> {
    let home = home_for_user(user)?;
    let config = load_babydra_config_from(&get_conf_path_for_home(&home));
    existing_file(&config.wallpaper.current)
}

fn existing_file(value: &str) -> Option<PathBuf> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let path = PathBuf::from(value);
    path.is_file().then_some(path)
}

fn user_home(user: &str, passwd: &str) -> Option<PathBuf> {
    for line in passwd.lines() {
        let mut fields = line.split(':');
        if fields.next() == Some(user) {
            let home = fields.nth(4)?;
            return Some(PathBuf::from(home));
        }
    }
    None
}

fn valid_username(user: &str) -> bool {
    !user.is_empty()
        && user
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_home_reads_the_sixth_passwd_field() {
        let passwd = "root:x:0:0:root:/root:/bin/bash\nuser:x:1000:1000::/home/user:/bin/zsh\n";
        assert_eq!(user_home("user", passwd), Some(PathBuf::from("/home/user")));
        assert_eq!(user_home("missing", passwd), None);
    }

    #[test]
    fn username_validation_rejects_passwd_delimiters() {
        assert!(valid_username("user-name_1"));
        assert!(!valid_username(""));
        assert!(!valid_username("user:name"));
        assert!(!valid_username("../user"));
    }

    #[test]
    fn existing_file_rejects_empty_and_missing_paths() {
        assert_eq!(existing_file(""), None);
        assert_eq!(existing_file("/nonexistent/babydra-avatar.png"), None);
        assert!(existing_file("/etc/passwd").is_some());
    }
}
