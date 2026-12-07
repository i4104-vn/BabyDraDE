mod errors;
pub(crate) mod usecase;

pub(crate) use errors::{ConfigError, LaunchError};
pub(crate) use usecase::{
    AutostartLauncher, CommandLauncher, LoadGesturePolicy, ShortcutRepository,
};
