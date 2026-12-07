use super::session::lock_session;
use crate::application::error::ApplicationError;
use crate::domain::lock::LockSession;
use std::sync::{Arc, Mutex};

pub struct RequestLockCommand;

pub struct RequestLockHandler {
    session: Arc<Mutex<LockSession>>,
}

impl RequestLockHandler {
    pub fn new(session: Arc<Mutex<LockSession>>) -> Self {
        Self { session }
    }

    pub fn execute(&self, _command: RequestLockCommand) -> Result<(), ApplicationError> {
        lock_session(&self.session).request().map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::lock::LockError;
    use common::enums::LockState;

    fn session() -> Arc<Mutex<LockSession>> {
        Arc::new(Mutex::new(LockSession::default()))
    }

    #[test]
    fn command_queues_a_lock_request() {
        let session = session();
        let handler = RequestLockHandler::new(session.clone());

        assert!(handler.execute(RequestLockCommand).is_ok());
        assert_eq!(
            session.lock().expect("session lock").state(),
            LockState::Requested
        );
    }

    #[test]
    fn command_keeps_an_existing_request() {
        let session = session();
        let handler = RequestLockHandler::new(session.clone());

        assert!(handler.execute(RequestLockCommand).is_ok());
        assert!(handler.execute(RequestLockCommand).is_ok());
        assert_eq!(
            session.lock().expect("session lock").state(),
            LockState::Requested
        );
    }

    #[test]
    fn command_rejects_a_request_while_active() {
        let session = session();
        session
            .lock()
            .expect("session lock")
            .begin_show()
            .expect("active session");
        let handler = RequestLockHandler::new(session);

        let error = handler
            .execute(RequestLockCommand)
            .expect_err("active session rejects request");

        assert!(matches!(
            error,
            ApplicationError::Lock(LockError::AlreadyActive)
        ));
    }
}
