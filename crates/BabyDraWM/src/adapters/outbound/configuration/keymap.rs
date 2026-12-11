use crate::application::ports::{ConfigError, ShortcutRepository};
use crate::domain::shortcuts::Shortcut;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

const DEFAULT_KEYMAP: &str = include_str!("../../../../resources/keymap.toml");

#[derive(Deserialize, Default)]
pub(super) struct ConfigFile {
    #[serde(default)]
    pub(super) shortcuts: HashMap<String, String>,
}

pub(crate) fn load() -> Vec<Shortcut> {
    let path = services::config::get_keymap_path();
    export_default(&path);

    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(e) => {
            tracing::warn!("cannot read keymap config {}: {}", path.display(), e);
            return Vec::new();
        }
    };

    let config = match toml::from_str::<ConfigFile>(&content) {
        Ok(config) => config,
        Err(e) => {
            tracing::warn!("cannot parse keymap config {}: {}", path.display(), e);
            return Vec::new();
        }
    };

    let shortcuts = parse_shortcuts(config);
    tracing::info!("loaded {} keymap shortcut(s)", shortcuts.len());
    shortcuts
}

fn parse_shortcuts(config: ConfigFile) -> Vec<Shortcut> {
    let mut entries: Vec<_> = config.shortcuts.into_iter().collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
        .into_iter()
        .filter_map(|(combo, command)| {
            let shortcut = Shortcut::from_combo(&combo, &command);
            if shortcut.is_none() {
                tracing::warn!("ignoring invalid keymap entry {:?}", combo);
            }
            shortcut
        })
        .collect()
}

#[derive(Debug, Default)]
pub(crate) struct KeymapRepository;

impl ShortcutRepository for KeymapRepository {
    fn load(&self) -> Result<Vec<Shortcut>, ConfigError> {
        Ok(load())
    }
}

pub(crate) fn spawn_watcher<F>(on_reload: F)
where
    F: Fn() + Send + Sync + 'static,
{
    let on_reload = Arc::new(on_reload);
    if let Err(e) = common::threading::spawn_registered("babydra-keymap-watch", move |stop| {
        let path = services::config::get_keymap_path();
        let mut last_mtime = file_mtime(&path);

        while !stop.sleep_or_stop(common::constants::application::KEYMAP_WATCH_INTERVAL) {
            let current = file_mtime(&path);
            if current.is_some() && current != last_mtime {
                last_mtime = current;
                tracing::info!("keymap config changed, reloading shortcuts");
                on_reload();
            }
        }
    }) {
        tracing::error!("failed to start keymap watcher: {}", e);
    }
}

fn file_mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn export_default(path: &Path) {
    if path.exists() {
        return;
    }

    if let Some(parent) = path.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            tracing::warn!(
                "cannot create keymap config directory {}: {}",
                parent.display(),
                error
            );
            return;
        }
    }

    if let Err(error) = fs::write(path, DEFAULT_KEYMAP) {
        tracing::warn!(
            "cannot export default keymap to {}: {}",
            path.display(),
            error
        );
    } else {
        tracing::info!("exported default keymap to {}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_real_config() {
        let raw = r#"
        [shortcuts]
        "W-A-e" = "emacs"
        "W-S-t" = "kitty"
        "bad" = "ignored"
        "W-X" = ""
        "#;
        let config: ConfigFile = toml::from_str(raw).unwrap();

        let shortcuts = parse_shortcuts(config);

        assert_eq!(shortcuts.len(), 2);
        let combos: Vec<_> = shortcuts
            .iter()
            .map(|s| (s.modifiers.as_str(), s.key.as_str()))
            .collect();
        assert!(combos.contains(&("W-A", "e")));
        assert!(combos.contains(&("W-S", "t")));
    }
}
