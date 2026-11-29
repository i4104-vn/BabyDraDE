
use std::ffi::OsStr;

use crate::core::shortcuts::Shortcut;

use super::{ConfigError, GesturePolicy, LaunchError};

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

pub(crate) trait RotationTarget {
    fn output_names(&self) -> Vec<String>;

    fn configured_transform(&self, name: &str) -> Option<smithay::utils::Transform>;

    fn current_transform(&self, name: &str) -> Option<smithay::utils::Transform>;

    fn apply_transforms(
        &mut self,
        transforms: &[(String, smithay::utils::Transform)],
        touch: smithay::utils::Transform,
    );
}
