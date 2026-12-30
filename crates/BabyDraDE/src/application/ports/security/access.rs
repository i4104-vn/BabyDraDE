use common::enums::ApplicationError;
use common::PowerAction;
use std::rc::Rc;

pub trait PasswordVerifier {
    fn verify(&self, username: &str, password: &str) -> bool;
}

pub trait LockScreenPresenter {
    fn present(&self, on_unlocked: Rc<dyn Fn()>) -> bool;
}

pub trait PowerActionPort: Send + Sync {
    fn execute(&self, action: PowerAction) -> Result<(), ApplicationError>;
}
