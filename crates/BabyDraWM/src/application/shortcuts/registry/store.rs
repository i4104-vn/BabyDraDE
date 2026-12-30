use super::entry::{resolve, Entry};
use super::RegistrationError;
use crate::domain::shortcuts::Mods;
#[cfg(test)]
use common::ShortcutManifest;
use common::{ShortcutBinding, ShortcutTarget};
use std::collections::BTreeMap;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Debug, Default)]
pub struct ShortcutRegistry {
    entries: RwLock<BTreeMap<(String, String), Entry>>,
}

impl ShortcutRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    fn read_entries(&self) -> RwLockReadGuard<'_, BTreeMap<(String, String), Entry>> {
        self.entries.read().unwrap_or_else(|e| e.into_inner())
    }

    fn write_entries(&self) -> RwLockWriteGuard<'_, BTreeMap<(String, String), Entry>> {
        self.entries.write().unwrap_or_else(|e| e.into_inner())
    }

    pub fn register(
        &self,
        owner: &str,
        binding: &ShortcutBinding,
    ) -> Result<(), RegistrationError> {
        let entry = resolve(binding)?;
        let mut entries = self.write_entries();
        entries.insert((owner.to_string(), binding.id.clone()), entry);
        Ok(())
    }

    pub fn unregister(&self, owner: &str, id: &str) -> bool {
        self.write_entries()
            .remove(&(owner.to_string(), id.to_string()))
            .is_some()
    }

    #[cfg(test)]
    pub fn unregister_owner(&self, owner: &str) -> usize {
        let mut entries = self.write_entries();
        let before = entries.len();
        entries.retain(|(registered_owner, _), _| registered_owner != owner);
        before - entries.len()
    }

    #[cfg(test)]
    pub fn retain_owners(&self, owners: &[String]) -> usize {
        let mut entries = self.write_entries();
        let before = entries.len();
        entries.retain(|(owner, _), _| owners.contains(owner));
        before - entries.len()
    }

    #[cfg(test)]
    pub fn sync_owner(&self, manifest: ShortcutManifest) -> usize {
        let mut resolved = Vec::new();
        for binding in manifest.bindings {
            match resolve(&binding) {
                Ok(entry) => resolved.push(((manifest.owner.clone(), binding.id.clone()), entry)),
                Err(e) => tracing::warn!(
                    "ignoring invalid shortcut {:?} from {}: {}",
                    binding.id,
                    manifest.owner,
                    e
                ),
            }
        }

        let mut entries = self.write_entries();
        entries.retain(|(owner, _), _| owner != &manifest.owner);
        let applied = resolved.len();
        entries.extend(resolved);
        applied
    }

    pub(crate) fn target_for(&self, mods: Mods, keysym: u32) -> Option<ShortcutTarget> {
        let entries = self.read_entries();
        entries
            .values()
            .find(|entry| entry.binding.enabled && entry.mods == mods && entry.keysym == keysym)
            .map(|entry| entry.binding.target.clone())
    }

    pub fn bindings(&self) -> Vec<(String, ShortcutBinding)> {
        self.read_entries()
            .iter()
            .map(|((owner, _), entry)| (owner.clone(), entry.binding.clone()))
            .collect()
    }
}
