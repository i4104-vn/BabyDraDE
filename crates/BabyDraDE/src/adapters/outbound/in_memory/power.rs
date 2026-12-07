use crate::application::error::ApplicationError;
use crate::application::ports::PowerActionPort;
use common::PowerAction;
use std::sync::Mutex;

#[derive(Default)]
pub struct InMemoryPowerActionPort {
    pub executed: Mutex<Vec<PowerAction>>,
    pub failure: Mutex<Option<String>>,
}

impl InMemoryPowerActionPort {
    pub fn failing(reason: impl Into<String>) -> Self {
        Self {
            executed: Mutex::new(Vec::new()),
            failure: Mutex::new(Some(reason.into())),
        }
    }

    pub fn recorded(&self) -> Vec<PowerAction> {
        self.executed
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}

impl PowerActionPort for InMemoryPowerActionPort {
    fn execute(&self, action: PowerAction) -> Result<(), ApplicationError> {
        if let Some(reason) = self
            .failure
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
        {
            return Err(ApplicationError::PowerActionFailed(reason));
        }
        self.executed
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(action);
        Ok(())
    }
}
