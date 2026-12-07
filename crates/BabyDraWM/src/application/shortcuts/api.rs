use crate::application::shortcuts::{RegistrationError, ShortcutRegistry};
use common::ShortcutBinding;
use std::sync::{Arc, OnceLock};

static REGISTRY: OnceLock<Arc<ShortcutRegistry>> = OnceLock::new();

pub(crate) fn publish(registry: Arc<ShortcutRegistry>) {
    let _ = REGISTRY.set(registry);
}

fn registry() -> Result<&'static Arc<ShortcutRegistry>, RegistrationError> {
    REGISTRY.get().ok_or(RegistrationError::NotReady)
}

pub(crate) fn register(owner: &str, binding: ShortcutBinding) -> Result<(), RegistrationError> {
    registry()?.register(owner, binding)
}

pub(crate) fn unregister(owner: &str, id: &str) -> Result<bool, RegistrationError> {
    Ok(registry()?.unregister(owner, id))
}

pub(crate) fn bindings() -> Result<Vec<(String, ShortcutBinding)>, RegistrationError> {
    Ok(registry()?.bindings())
}
