use services::config::{load_display_config_from, models::DisplayConfig};
use std::path::{Path, PathBuf};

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
