use common::enums::ApplicationError;
use common::PowerAction;

pub trait PowerActionPort: Send + Sync {
    fn execute(&self, action: PowerAction) -> Result<(), ApplicationError>;
}
