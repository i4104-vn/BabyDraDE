use crate::application::ports::{ConfigError, ShortcutRepository};
use crate::domain::shortcuts::{parse_combo, Shortcut};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{Duration, SystemTime};

const DEFAULT_KEYMAP: &str = include_str!("../../../../resources/keymap.toml");
const WATCH_INTERVAL: Duration = Duration::from_secs(2);
static WATCHER_STARTED: OnceLock<()> = OnceLock::new();

pub(crate) type SharedShortcuts = Arc<RwLock<Vec<Shortcut>>>;

#[derive(Deserialize, Default)]
pub(super) struct ConfigFile {
    #[serde(default)]
    pub(super) shortcuts: HashMap<String, String>,
}

pub(crate) fn load() -> Vec<Shortcut> {
    let path = services::config::get_keymap_path();
    export_default(&path);
    let mut shortcuts = Vec::new();

    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(e) => {
            tracing::warn!("cannot read keymap config {}: {}", path.display(), e);
            return shortcuts;
        }
    };

    let config = match toml::from_str::<ConfigFile>(&content) {
        Ok(config) => config,
        Err(e) => {
            tracing::warn!("cannot parse keymap config {}: {}", path.display(), e);
            return shortcuts;
        }
    };

    let mut entries: Vec<_> = config.shortcuts.into_iter().collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (combo, command) in entries {
        let Some((modifiers, key)) = parse_combo(&combo) else {
            tracing::warn!("ignoring invalid keymap combo {:?}", combo);
            continue;
        };
        if command.trim().is_empty() {
            tracing::warn!("ignoring empty command for combo {:?}", combo);
            continue;
        }
        shortcuts.push(Shortcut {
            modifiers,
            key,
            command,
            enabled: true,
        });
    }

    tracing::info!("loaded {} keymap shortcut(s)", shortcuts.len());
    shortcuts
}

#[derive(Debug, Default)]
pub(crate) struct KeymapRepository;

impl ShortcutRepository for KeymapRepository {
    fn load(&self) -> Result<Vec<Shortcut>, ConfigError> {
        Ok(load())
    }
}

pub(crate) fn spawn_watcher(shared: SharedShortcuts) {
    if WATCHER_STARTED.set(()).is_err() {
        return;
    }

    if let Err(e) = common::threading::spawn_registered("babydra-keymap-watch", move |stop| {
        let path = services::config::get_keymap_path();
        let mut last_mtime = file_mtime(&path);

        while !stop.sleep_or_stop(WATCH_INTERVAL) {
            let current = file_mtime(&path);
            if current.is_some() && current != last_mtime {
                last_mtime = current;
                tracing::info!("keymap config changed, reloading shortcuts");
                *shared.write().unwrap_or_else(|e| e.into_inner()) = load();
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
        assert_eq!(config.shortcuts.len(), 4);

        let mut shortcuts = Vec::new();
        for (combo, command) in config.shortcuts {
            if let Some((modifiers, key)) = parse_combo(&combo) {
                if !command.trim().is_empty() {
                    shortcuts.push(Shortcut {
                        modifiers,
                        key,
                        command,
                        enabled: true,
                    });
                }
            }
        }
        assert_eq!(shortcuts.len(), 2);
        let combos: Vec<_> = shortcuts
            .iter()
            .map(|s| (s.modifiers.as_str(), s.key.as_str()))
            .collect();
        assert!(combos.contains(&("W-A", "e")));
        assert!(combos.contains(&("W-S", "t")));
    }
}
