use super::session::lock_session;
use crate::domain::lock::LockSession;
use std::sync::{Arc, Mutex};

pub struct TakeLockRequestCommand;

pub struct TakeLockRequestHandler {
    session: Arc<Mutex<LockSession>>,
}

impl TakeLockRequestHandler {
    pub fn new(session: Arc<Mutex<LockSession>>) -> Self {
        Self { session }
    }

    pub fn execute(&self, _command: TakeLockRequestCommand) -> bool {
        lock_session(&self.session).take_request()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_takes_a_queued_request_once() {
        let session = Arc::new(Mutex::new(LockSession::default()));
        session
            .lock()
            .expect("session lock")
            .request()
            .expect("request queued");
        let handler = TakeLockRequestHandler::new(session);

        assert!(handler.execute(TakeLockRequestCommand));
        assert!(!handler.execute(TakeLockRequestCommand));
    }

    #[test]
    fn command_ignores_an_idle_session() {
        let session = Arc::new(Mutex::new(LockSession::default()));
        let handler = TakeLockRequestHandler::new(session);

        assert!(!handler.execute(TakeLockRequestCommand));
    }
}
