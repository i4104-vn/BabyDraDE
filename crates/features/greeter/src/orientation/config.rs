use services::config::{load_display_config_from, models::DisplayConfig};
<<<<<<< HEAD
use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};
=======
use std::path::{Path, PathBuf};
>>>>>>> refs/remotes/origin/main

pub(super) fn find_config() -> Option<PathBuf> {
    let mut candidates = Vec::new();

    if let Some(user) = crate::config::get_last_user() {
        if let Some(path) = crate::config::display_config_path_for_user(&user) {
            candidates.push(path);
        }
    }

    candidates.push(services::config::get_display_config_path());

    if let Ok(entries) = std::fs::read_dir("/home") {
        let mut homes: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();
        homes.sort();
        candidates.extend(
            homes
                .into_iter()
                .map(|home| services::config::get_display_config_path_for_home(&home)),
        );
    }

    candidates
        .into_iter()
        .find(|path| path.is_file())
        .inspect(|path| {
            tracing::info!("greeter: using display config {path:?}");
        })
}

pub(super) fn load_config(path: &Path) -> DisplayConfig {
    load_display_config_from(path)
}
<<<<<<< HEAD

fn valid_username(user: &str) -> bool {
    !user.is_empty()
        && user
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub(super) fn user_home(user: &str, passwd: &str) -> Option<PathBuf> {
    for line in passwd.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.first() == Some(&user) && fields.len() > 5 {
            return Some(PathBuf::from(fields[5]));
        }
    }
    None
}
=======
>>>>>>> refs/remotes/origin/main
