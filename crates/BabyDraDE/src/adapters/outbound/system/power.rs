use crate::application::ports::PowerActionPort;
use common::enums::ApplicationError;
use common::PowerAction;
use services::system::power::execute_power_action;

#[derive(Default)]
pub struct SystemPowerAdapter;

impl PowerActionPort for SystemPowerAdapter {
    fn execute(&self, action: PowerAction) -> Result<(), ApplicationError> {
        execute_power_action(action)
    }
}
