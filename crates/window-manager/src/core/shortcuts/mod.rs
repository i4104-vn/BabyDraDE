
pub(crate) mod matcher;
pub(crate) mod parser;
pub(crate) mod registry;
mod service;

pub(crate) use crate::core::models::shortcuts::{Mods, ResolvedShortcut, Shortcut};

pub(crate) use matcher::command_for;
pub(crate) use parser::{parse_combo, parse_modifiers, to_keysym};
pub(crate) use registry::ShortcutRegistry;
pub(crate) use service::ShortcutService;

#[allow(clippy::module_inception)]
pub(crate) mod app {

    pub use crate::core::shortcuts::registry::{RegistrationError, ShortcutRegistry};
    pub(crate) use crate::core::shortcuts::service::ShortcutService;
}
