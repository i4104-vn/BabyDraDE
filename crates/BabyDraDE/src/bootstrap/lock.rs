use crate::adapters::inbound::lock::GtkLockPresenter;
use crate::adapters::outbound::pam::PamPasswordVerifier;
use crate::application::commands::lock::{
    AuthenticateHandler, RequestLockCommand, RequestLockHandler, ShowLockScreenCommand,
    ShowLockScreenHandler, TakeLockRequestCommand, TakeLockRequestHandler,
};
use crate::application::error::ApplicationError;
use crate::application::ports::{CapturePort, DesktopPort};
use crate::domain::lock::{LockError, LockSession};
use std::sync::{Arc, Mutex, OnceLock};

fn session() -> &'static Arc<Mutex<LockSession>> {
    static SESSION: OnceLock<Arc<Mutex<LockSession>>> = OnceLock::new();
    SESSION.get_or_init(|| Arc::new(Mutex::new(LockSession::default())))
}

pub fn request() {
    let handler = RequestLockHandler::new(session().clone());
    if let Err(error) = handler.execute(RequestLockCommand) {
        if !matches!(error, ApplicationError::Lock(LockError::AlreadyActive)) {
            tracing::warn!("cannot queue lock screen: {error}");
        }
    }
}

pub fn take_request() -> bool {
    TakeLockRequestHandler::new(session().clone()).execute(TakeLockRequestCommand)
}

pub fn show(app: &gtk4::Application, desktop: Arc<dyn DesktopPort>, capture: Arc<dyn CapturePort>) {
    let presenter = GtkLockPresenter::new(
        app.clone(),
        AuthenticateHandler::new(PamPasswordVerifier),
        desktop,
        capture,
    );
    let handler = ShowLockScreenHandler::new(session().clone(), presenter);

    if let Err(error) = handler.execute(ShowLockScreenCommand) {
        if !matches!(
            error,
            ApplicationError::Lock(LockError::AlreadyActive)
                | ApplicationError::LockScreenUnavailable
        ) {
            tracing::warn!("cannot show lock screen: {error}");
        }
    }
}
