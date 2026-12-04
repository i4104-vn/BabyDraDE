pub mod service;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk4::prelude::*;

use crate::modules::shell::topbar::island::{
    IslandCtx, IslandFeature, NotchWidget, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use service::ImeSnapshot;

pub const PRIORITY: u32 = 96;
pub const SHOW_DURATION: Duration = Duration::from_secs(2);
const ICON: &str = "settings";

pub struct ImeFeature {
    widgets: NotchWidget,
    last: Rc<RefCell<Option<ImeSnapshot>>>,
}

impl ImeFeature {
    pub fn new() -> Self {
        Self {
            widgets: NotchWidget::new(ICON, ""),
            last: Rc::new(RefCell::new(None)),
        }
    }
}

impl Default for ImeFeature {
    fn default() -> Self {
        Self::new()
    }
}

impl IslandFeature for ImeFeature {
    fn id(&self) -> &'static str {
        "system_ime"
    }

    fn priority(&self) -> u32 {
        PRIORITY
    }

    fn size(&self) -> (i32, i32) {
        (CAPSULE_WIDTH, CAPSULE_HEIGHT)
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        let widgets = self.widgets.clone();
        let last = self.last.clone();
        let ctx = ctx.clone();

        crate::modules::shell::topbar::bridge::on_ime_event(move |event| {
            let Some(snapshot) = ImeSnapshot::from_event(event) else {
                return;
            };
            let previous = last.borrow().clone();
            let Some(previous) = previous else {
                *last.borrow_mut() = Some(snapshot);
                return;
            };
            if previous == snapshot {
                return;
            }

            let title = snapshot.title(&previous);
            *last.borrow_mut() = Some(snapshot);
            widgets.update_all(ICON, &title, "");
            ctx.override_show_for(SHOW_DURATION);
            ctx.tick();
        });

        self.widgets.container.clone().upcast()
    }
}
