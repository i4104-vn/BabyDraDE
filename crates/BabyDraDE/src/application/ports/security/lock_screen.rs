use std::rc::Rc;

pub trait LockScreenPresenter {
    fn present(&self, on_unlocked: Rc<dyn Fn()>) -> bool;
}
