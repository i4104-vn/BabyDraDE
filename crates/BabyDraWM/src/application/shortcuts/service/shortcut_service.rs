use crate::application::ports::{CommandLauncher, ShortcutRepository};
use crate::application::shortcuts::registry::{RegistrationError, ShortcutRegistry};
use crate::domain::shortcuts::{command_for, Mods, Shortcut};
use common::{ShortcutBinding, ShortcutTarget};
use std::sync::{Arc, RwLock};

pub(crate) struct ShortcutService {
    shortcuts: Arc<RwLock<Vec<Shortcut>>>,
    registry: Arc<ShortcutRegistry>,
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
            registry: Arc::new(ShortcutRegistry::new()),
            repository,
            launcher,
        }
    }

    pub(crate) fn target_for(&self, mods: Mods, keysym: u32) -> Option<ShortcutTarget> {
        self.registry.target_for(mods, keysym)
    }

    pub(crate) fn register(
        &self,
        owner: &str,
        binding: ShortcutBinding,
    ) -> Result<(), RegistrationError> {
        self.registry.register(owner, binding)
    }

    pub(crate) fn unregister(&self, owner: &str, id: &str) -> bool {
        self.registry.unregister(owner, id)
    }

    pub(crate) fn bindings(&self) -> Vec<(String, ShortcutBinding)> {
        self.registry.bindings()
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
