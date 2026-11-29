
use std::ffi::OsStr;

use tracing::{error, warn};

use crate::shared::ports::{AutostartLauncher, CommandLauncher, LaunchError};

fn try_spawn_detached(command: String) -> Result<(), LaunchError> {
    std::thread::Builder::new()
        .name("babydra-keymap-command".to_string())
        .spawn(move || {
            match std::process::Command::new("sh")
                .arg("-c")
                .arg(&command)
                .status()
            {
                Ok(status) if status.success() => {}
                Ok(status) => warn!("keymap command {:?} exited with {}", command, status),
                Err(e) => error!("failed to run keymap command {:?}: {}", command, e),
            }
        })
        .map(|_| ())
        .map_err(|e| LaunchError {
            message: e.to_string(),
        })
}

#[derive(Debug, Default)]
pub(crate) struct ShortcutCommandLauncher;

impl CommandLauncher for ShortcutCommandLauncher {
    fn launch(&self, command: &str) -> Result<(), LaunchError> {
        try_spawn_detached(command.to_string())
    }
}

#[derive(Debug, Default)]
pub(crate) struct ProcessLauncher;

impl AutostartLauncher for ProcessLauncher {
    type Child = std::process::Child;

    fn spawn(&self, command: &str, wayland_display: &OsStr) -> Result<Self::Child, LaunchError> {
        std::process::Command::new("sh")
            .arg("-c")
            .arg(command)
            .env("WAYLAND_DISPLAY", wayland_display)
            .spawn()
            .map_err(|err| LaunchError {
                message: err.to_string(),
            })
    }
}
