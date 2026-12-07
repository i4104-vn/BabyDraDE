use crate::adapters::inbound::topbar::island::services::poller::spawn_poller;
use crate::adapters::inbound::topbar::island::{
    IslandCtx, IslandFeature, NotchWidget, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use crate::application::ports::TopbarReadPort;
pub use common::constants::island::BRIGHTNESS_PRIORITY as PRIORITY;
use common::constants::island::{
    BRIGHTNESS_CHANGE_THRESHOLD, BRIGHTNESS_POLL_INTERVAL as POLL_INTERVAL,
    BRIGHTNESS_SHOW_DURATION as SHOW_DURATION,
};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

fn icon_for(value: f64) -> &'static str {
    if value <= 20.0 {
        "brightness-low"
    } else if value <= 70.0 {
        "brightness-medium"
    } else {
        "brightness"
    }
}

fn label_for(value: f64) -> String {
    format!("{:.0}%", value.clamp(0.0, 100.0).round())
}

pub struct BrightnessFeature {
    widgets: NotchWidget,
    last: Rc<RefCell<f64>>,
    initialized: Rc<Cell<bool>>,
    reader: Arc<dyn TopbarReadPort>,
}

impl BrightnessFeature {
    pub fn new(initial: f64, reader: Arc<dyn TopbarReadPort>) -> Self {
        Self {
            widgets: NotchWidget::with_value(
                icon_for(initial),
                &trans("common.brightness"),
                &label_for(initial),
            ),
            last: Rc::new(RefCell::new(initial)),
            initialized: Rc::new(Cell::new(false)),
            reader,
        }
    }
}

impl IslandFeature for BrightnessFeature {
    fn id(&self) -> &'static str {
        "system_brightness"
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
        let initialized = self.initialized.clone();
        let ctx = ctx.clone();
        let reader = self.reader.clone();

        spawn_poller(
            "island-brightness",
            POLL_INTERVAL,
            move || reader.brightness(),
            move |value| {
                if !initialized.replace(true) {
                    *last.borrow_mut() = value;
                    return;
                }
                if (value - *last.borrow()).abs() >= BRIGHTNESS_CHANGE_THRESHOLD {
                    *last.borrow_mut() = value;
                    widgets.update(icon_for(value), &label_for(value));
                    ctx.override_show_for(SHOW_DURATION);
                    ctx.tick();
                }
            },
        );

        self.widgets.container.clone().upcast()
    }
}
