use crate::application::ports::{CommandLauncher, ShortcutRepository};
use crate::domain::shortcuts::{command_for, Mods, Shortcut};
use std::sync::{Arc, RwLock};

pub(crate) struct ShortcutService {
    shortcuts: Arc<RwLock<Vec<Shortcut>>>,
    repository: Arc<dyn ShortcutRepository + Send + Sync>,
    launcher: Arc<dyn CommandLauncher + Send + Sync>,
}

impl ShortcutService {
    pub(crate) fn new(
        repository: Arc<dyn ShortcutRepository + Send + Sync>,
        launcher: Arc<dyn CommandLauncher + Send + Sync>,
    ) -> Self {
        let initial = match repository.load() {
            Ok(shortcuts) => shortcuts,
            Err(e) => {
                tracing::warn!("cannot load initial shortcut table: {e}");
                Vec::new()
            }
        };
        Self {
            shortcuts: Arc::new(RwLock::new(initial)),
            repository,
            launcher,
        }
    }

    pub(crate) fn shared(&self) -> &Arc<RwLock<Vec<Shortcut>>> {
        &self.shortcuts
    }

    pub(crate) fn command_for(&self, mods: Mods, keysym: u32) -> Option<String> {
        let guard = self.shortcuts.read().unwrap_or_else(|e| e.into_inner());
        command_for(mods, keysym, &guard)
    }

    pub(crate) fn reload(&self) {
        match self.repository.load() {
            Ok(shortcuts) => {
                *self.shortcuts.write().unwrap_or_else(|e| e.into_inner()) = shortcuts;
            }
            Err(e) => tracing::warn!("kept previous shortcut table after load error: {e}"),
        }
    }

    pub(crate) fn launch(&self, command: String) {
        if let Err(e) = self.launcher.launch(&command) {
            tracing::warn!("failed to launch shortcut command {command:?}: {e}");
        }
    }
}
