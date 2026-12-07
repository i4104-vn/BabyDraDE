use crate::application::ports::PowerActionPort;
use common::PowerAction;
use std::sync::Arc;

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

    pub fn execute(&self, command: ExecutePowerActionCommand) -> Result<(), String> {
        self.port.execute(command.action)
    }
}
