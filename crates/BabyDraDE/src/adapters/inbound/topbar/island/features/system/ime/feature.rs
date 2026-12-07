use crate::adapters::inbound::topbar::bridge;
use crate::adapters::inbound::topbar::island::{
    IslandCtx, IslandFeature, NotchWidget, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use crate::domain::island::ImeSnapshot;
use common::constants::island::IME_ICON as ICON;
pub use common::constants::island::IME_PRIORITY as PRIORITY;
use common::constants::island::IME_SHOW_DURATION as SHOW_DURATION;
use common::protocol::Event;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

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

        bridge::on_ime_event(move |event| {
            let Event::ImeStateChanged {
                language, method, ..
            } = event
            else {
                return;
            };
            let snapshot = ImeSnapshot::new(language.clone(), method.clone());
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
