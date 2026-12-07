use common::enums::LockState;

use super::error::LockError;

#[derive(Debug, Default)]
pub struct LockSession {
    state: LockState,
}

impl LockSession {
    pub fn state(&self) -> LockState {
        self.state
    }

    pub fn request(&mut self) -> Result<(), LockError> {
        match self.state {
            LockState::Idle => {
                self.state = LockState::Requested;
                Ok(())
            }
            LockState::Requested => Ok(()),
            LockState::Active => Err(LockError::AlreadyActive),
        }
    }

    pub fn take_request(&mut self) -> bool {
        if self.state == LockState::Requested {
            self.state = LockState::Idle;
            true
        } else {
            false
        }
    }

    pub fn begin_show(&mut self) -> Result<(), LockError> {
        match self.state {
            LockState::Idle | LockState::Requested => {
                self.state = LockState::Active;
                Ok(())
            }
            LockState::Active => Err(LockError::AlreadyActive),
        }
    }

    pub fn finish(&mut self) {
        self.state = LockState::Idle;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_moves_idle_session_to_requested() {
        let mut session = LockSession::default();

        assert_eq!(session.request(), Ok(()));
        assert_eq!(session.state(), LockState::Requested);
    }

    #[test]
    fn repeated_request_keeps_session_requested() {
        let mut session = LockSession::default();

        assert_eq!(session.request(), Ok(()));
        assert_eq!(session.request(), Ok(()));
        assert_eq!(session.state(), LockState::Requested);
    }

    #[test]
    fn request_is_rejected_while_active() {
        let mut session = LockSession::default();
        session.begin_show().expect("session becomes active");

        assert_eq!(session.request(), Err(LockError::AlreadyActive));
        assert_eq!(session.state(), LockState::Active);
    }

    #[test]
    fn take_request_consumes_only_a_queued_request() {
        let mut session = LockSession::default();
        session.request().expect("request queued");

        assert!(session.take_request());
        assert_eq!(session.state(), LockState::Idle);
        assert!(!session.take_request());
    }

    #[test]
    fn show_starts_from_idle_or_requested() {
        let mut requested = LockSession::default();
        requested.request().expect("request queued");
        assert_eq!(requested.begin_show(), Ok(()));
        assert_eq!(requested.state(), LockState::Active);

        let mut idle = LockSession::default();
        assert_eq!(idle.begin_show(), Ok(()));
        assert_eq!(idle.state(), LockState::Active);
    }

    #[test]
    fn show_is_rejected_while_active() {
        let mut session = LockSession::default();
        session.begin_show().expect("session becomes active");

        assert_eq!(session.begin_show(), Err(LockError::AlreadyActive));
    }

    #[test]
    fn finish_returns_session_to_idle() {
        let mut session = LockSession::default();
        session.begin_show().expect("session becomes active");

        session.finish();

        assert_eq!(session.state(), LockState::Idle);
        assert_eq!(session.begin_show(), Ok(()));
    }
}
