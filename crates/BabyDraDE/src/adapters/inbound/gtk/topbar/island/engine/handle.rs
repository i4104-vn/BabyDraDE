use crate::domain::island::ViewState;
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone)]
pub struct IslandViewHandle {
    pub(crate) state: Rc<ViewState>,
}

impl IslandViewHandle {
    pub fn show(&self) {
        self.state.show();
    }

    pub fn show_for(&self, duration: Duration) {
        self.state.show_for(duration);
    }

    pub fn hide(&self) {
        self.state.hide();
    }

    pub fn override_show(&self) {
        self.state.show();
    }

    pub fn override_show_for(&self, duration: Duration) {
        self.state.show_for(duration);
    }

    pub fn release_override(&self) {
        self.state.hide();
    }
}
