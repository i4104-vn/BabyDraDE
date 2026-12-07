use crate::adapters::inbound::topbar::island::services::poller::spawn_poller;
use crate::adapters::inbound::topbar::island::{
    IslandCtx, IslandFeature, NotchWidget, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use crate::application::ports::TopbarReadPort;
use crate::domain::island::VolumeState;
pub use common::constants::island::VOLUME_PRIORITY as PRIORITY;
use common::constants::island::{
    VOLUME_CHANGE_THRESHOLD, VOLUME_POLL_INTERVAL as POLL_INTERVAL,
    VOLUME_SHOW_DURATION as SHOW_DURATION,
};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

fn icon_for(volume: f64, muted: bool) -> &'static str {
    if muted || volume == 0.0 {
        "volume-mute"
    } else if volume <= 45.0 {
        "volume-low"
    } else {
        "volume"
    }
}

fn label_for(volume: f64, muted: bool) -> String {
    if muted {
        "Mute".to_string()
    } else {
        format!("{:.0}%", volume.round())
    }
}

pub struct VolumeFeature {
    widgets: NotchWidget,
    last: Rc<RefCell<VolumeState>>,
    initialized: Rc<Cell<bool>>,
    reader: Arc<dyn TopbarReadPort>,
}

impl VolumeFeature {
    pub fn new(initial: VolumeState, reader: Arc<dyn TopbarReadPort>) -> Self {
        Self {
            widgets: NotchWidget::with_value(
                icon_for(initial.volume(), initial.muted()),
                &trans("volume.title"),
                &label_for(initial.volume(), initial.muted()),
            ),
            last: Rc::new(RefCell::new(initial)),
            initialized: Rc::new(Cell::new(false)),
            reader,
        }
    }
}

impl IslandFeature for VolumeFeature {
    fn id(&self) -> &'static str {
        "system_volume"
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
            "island-volume",
            POLL_INTERVAL,
            move || reader.volume_state(),
            move |state| {
                let previous = *last.borrow();
                if !initialized.replace(true) {
                    *last.borrow_mut() = state;
                    return;
                }
                if (state.volume() - previous.volume()).abs() >= VOLUME_CHANGE_THRESHOLD
                    || state.muted() != previous.muted()
                {
                    *last.borrow_mut() = state;
                    widgets.update(
                        icon_for(state.volume(), state.muted()),
                        &label_for(state.volume(), state.muted()),
                    );
                    ctx.override_show_for(SHOW_DURATION);
                    ctx.tick();
                }
            },
        );

        self.widgets.container.clone().upcast()
    }
}
