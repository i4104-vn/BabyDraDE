use super::session::lock_session;
use crate::application::ports::LockScreenPresenter;
use crate::domain::lock::LockSession;
use common::enums::ApplicationError;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

pub struct ShowLockScreenCommand;

pub struct ShowLockScreenHandler<P: LockScreenPresenter> {
    session: Arc<Mutex<LockSession>>,
    presenter: P,
}

impl<P: LockScreenPresenter> ShowLockScreenHandler<P> {
    pub fn new(session: Arc<Mutex<LockSession>>, presenter: P) -> Self {
        Self { session, presenter }
    }

    pub fn execute(&self, _command: ShowLockScreenCommand) -> Result<(), ApplicationError> {
        lock_session(&self.session)
            .begin_show()
            .map_err(ApplicationError::from)?;

        let session = self.session.clone();
        let on_unlocked: Rc<dyn Fn()> = Rc::new(move || {
            lock_session(&session).finish();
        });

        if self.presenter.present(on_unlocked) {
            Ok(())
        } else {
            lock_session(&self.session).finish();
            Err(ApplicationError::LockScreenUnavailable)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::enums::LockError;
    use std::cell::RefCell;

    struct FakeInner {
        available: bool,
        callback: RefCell<Option<Rc<dyn Fn()>>>,
    }

    #[derive(Clone)]
    struct FakePresenter {
        inner: Rc<FakeInner>,
    }

    impl FakePresenter {
        fn new(available: bool) -> Self {
            Self {
                inner: Rc::new(FakeInner {
                    available,
                    callback: RefCell::new(None),
                }),
            }
        }

        fn unlock(&self) {
            let callback = self.inner.callback.borrow().clone();
            callback.expect("presenter received an unlock callback")();
        }
    }

    impl LockScreenPresenter for FakePresenter {
        fn present(&self, on_unlocked: Rc<dyn Fn()>) -> bool {
            if !self.inner.available {
                return false;
            }
            *self.inner.callback.borrow_mut() = Some(on_unlocked);
            true
        }
    }

    fn session() -> Arc<Mutex<LockSession>> {
        Arc::new(Mutex::new(LockSession::default()))
    }

    #[test]
    fn command_presents_and_marks_the_session_active() {
        let session = session();
        let presenter = FakePresenter::new(true);
        let handler = ShowLockScreenHandler::new(session.clone(), presenter.clone());

        assert!(handler.execute(ShowLockScreenCommand).is_ok());
        assert_eq!(
            session.lock().expect("session lock").request(),
            Err(LockError::AlreadyActive)
        );

        presenter.unlock();

        assert!(!session.lock().expect("session lock").take_request());
        assert_eq!(session.lock().expect("session lock").begin_show(), Ok(()));
    }

    #[test]
    fn command_rejects_a_second_presentation() {
        let session = session();
        let presenter = FakePresenter::new(true);
        let handler = ShowLockScreenHandler::new(session, presenter);

        assert!(handler.execute(ShowLockScreenCommand).is_ok());
        let error = handler
            .execute(ShowLockScreenCommand)
            .expect_err("active session rejects presentation");

        assert!(matches!(
            error,
            ApplicationError::Lock(LockError::AlreadyActive)
        ));
    }

    #[test]
    fn command_resets_the_session_when_no_surface_is_available() {
        let session = session();
        let handler = ShowLockScreenHandler::new(session.clone(), FakePresenter::new(false));

        let error = handler
            .execute(ShowLockScreenCommand)
            .expect_err("unavailable surface fails");

        assert!(matches!(error, ApplicationError::LockScreenUnavailable));
        assert!(!session.lock().expect("session lock").take_request());
        assert_eq!(session.lock().expect("session lock").begin_show(), Ok(()));
    }
}
