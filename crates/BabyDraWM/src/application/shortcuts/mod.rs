pub mod api;
pub(crate) mod registry;
pub(crate) mod service;

pub(crate) use registry::{RegistrationError, ShortcutRegistry};
pub(crate) use service::ShortcutService;
