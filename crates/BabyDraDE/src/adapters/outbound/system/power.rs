use crate::application::error::ApplicationError;
use crate::application::ports::PowerActionPort;
use common::PowerAction;
use std::process::Command;

#[derive(Default)]
pub struct SystemPowerAdapter;

impl PowerActionPort for SystemPowerAdapter {
    fn execute(&self, action: PowerAction) -> Result<(), ApplicationError> {
        if let Some(argument) = action.systemctl_arg() {
            return Command::new("systemctl")
                .arg(argument)
                .spawn()
                .map(|_| ())
                .map_err(|error| ApplicationError::PowerActionFailed(error.to_string()));
        }

        let session = std::env::var("XDG_SESSION_ID").unwrap_or_default();
        let result = if session.is_empty() {
            Command::new("pkill").args(["-fi", "babydrade"]).spawn()
        } else {
            Command::new("loginctl")
                .args(["terminate-session", &session])
                .spawn()
        };
        result
            .map(|_| ())
            .map_err(|error| ApplicationError::PowerActionFailed(error.to_string()))
    }
}
