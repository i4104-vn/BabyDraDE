use super::{ConfigError, LaunchError};
use crate::domain::shortcuts::Shortcut;
use crate::domain::GesturePolicy;
use std::ffi::OsStr;

pub(crate) trait ShortcutRepository {
    fn load(&self) -> Result<Vec<Shortcut>, ConfigError>;
}

pub(crate) trait CommandLauncher {
    fn launch(&self, command: &str) -> Result<(), LaunchError>;
}

pub(crate) trait AutostartLauncher {
    type Child;

    fn spawn(&self, command: &str, wayland_display: &OsStr) -> Result<Self::Child, LaunchError>;
}

pub(crate) type LoadGesturePolicy = fn() -> GesturePolicy;
