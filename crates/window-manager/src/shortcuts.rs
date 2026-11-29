
use std::sync::{Arc, OnceLock};

pub use common::{ShortcutBinding, ShortcutTarget};

pub use crate::core::shortcuts::app::{RegistrationError, ShortcutRegistry};

static REGISTRY: OnceLock<Arc<ShortcutRegistry>> = OnceLock::new();

pub(crate) fn publish(registry: Arc<ShortcutRegistry>) {
    let _ = REGISTRY.set(registry);
}

fn registry() -> Result<&'static Arc<ShortcutRegistry>, RegistrationError> {
    REGISTRY.get().ok_or(RegistrationError::NotReady)
}

pub fn handle() -> Option<Arc<ShortcutRegistry>> {
    REGISTRY.get().cloned()
}

pub fn register(owner: &str, binding: ShortcutBinding) -> Result<(), RegistrationError> {
    registry()?.register(owner, binding)
}

pub fn bind(
    owner: &str,
    id: &str,
    combo: &str,
    target: ShortcutTarget,
) -> Result<(), RegistrationError> {
    register(
        owner,
        ShortcutBinding {
            id: id.to_string(),
            combo: combo.to_string(),
            target,
            enabled: true,
        },
    )
}

pub fn unregister(owner: &str, id: &str) -> Result<bool, RegistrationError> {
    Ok(registry()?.unregister(owner, id))
}

pub fn unregister_owner(owner: &str) -> Result<usize, RegistrationError> {
    Ok(registry()?.unregister_owner(owner))
}

pub fn bindings() -> Result<Vec<(String, ShortcutBinding)>, RegistrationError> {
    Ok(registry()?.bindings())
}
