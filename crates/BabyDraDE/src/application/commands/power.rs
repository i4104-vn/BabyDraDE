use crate::application::ports::PowerActionPort;
use common::enums::ApplicationError;
use common::PowerAction;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct ExecutePowerActionCommand {
    pub action: PowerAction,
}

pub struct ExecutePowerActionHandler {
    port: Arc<dyn PowerActionPort>,
}

impl ExecutePowerActionHandler {
    pub fn new(port: Arc<dyn PowerActionPort>) -> Self {
        Self { port }
    }

    pub fn execute(&self, command: ExecutePowerActionCommand) -> Result<(), ApplicationError> {
        self.port.execute(command.action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::outbound::in_memory::InMemoryPowerActionPort;

    #[test]
    fn executes_requested_power_action() {
        let port = Arc::new(InMemoryPowerActionPort::default());
        let handler = ExecutePowerActionHandler::new(port.clone());

        let result = handler.execute(ExecutePowerActionCommand {
            action: PowerAction::Reboot,
        });

        assert_eq!(result, Ok(()));
        assert_eq!(port.recorded(), vec![PowerAction::Reboot]);
    }

    #[test]
    fn propagates_port_failure_as_application_error() {
        let port = Arc::new(InMemoryPowerActionPort::failing("denied"));
        let handler = ExecutePowerActionHandler::new(port);

        let result = handler.execute(ExecutePowerActionCommand {
            action: PowerAction::Shutdown,
        });

        assert_eq!(
            result,
            Err(ApplicationError::PowerActionFailed("denied".to_string()))
        );
    }
}
