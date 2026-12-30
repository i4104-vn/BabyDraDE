use crate::adapters::inbound::topbar::island::services::poller::spawn_poller;
use crate::adapters::inbound::topbar::island::{
    IslandCtx, IslandFeature, NotchWidget, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use crate::application::ports::TopbarReadPort;
use crate::domain::island::{BatteryNotice, BatteryReading, BatteryWatch};
use common::constants::island::BATTERY_PRIORITY;
use common::constants::island::{
    BATTERY_POLL_INTERVAL, BATTERY_SHOW_DURATION, LOW_BATTERY_PERCENTAGE,
};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

fn presentation(reading: Option<BatteryReading>) -> (&'static str, String, String) {
    let Some(reading) = reading else {
        return ("battery", String::new(), String::new());
    };
    let title = if reading.is_charging() {
        trans("island.charging")
    } else if reading.percentage() <= LOW_BATTERY_PERCENTAGE {
        trans("island.low_battery")
    } else {
        trans("panel.system")
    };
    ("battery", title, format!("{}%", reading.percentage()))
}

pub struct BatteryFeature {
    widgets: NotchWidget,
    state: Rc<RefCell<BatteryWatch>>,
    reader: Arc<dyn TopbarReadPort>,
}

impl BatteryFeature {
    pub fn new(
        initial: Option<BatteryReading>,
        ac_plugged: bool,
        reader: Arc<dyn TopbarReadPort>,
    ) -> Self {
        let (icon, title, value) = presentation(initial.clone());
        let source = if ac_plugged {
            common::enums::PowerSource::Ac
        } else {
            common::enums::PowerSource::Battery
        };
        Self {
            widgets: NotchWidget::with_value(icon, &title, &value),
            state: Rc::new(RefCell::new(BatteryWatch::new(initial.as_ref(), source))),
            reader,
        }
    }
}

impl IslandFeature for BatteryFeature {
    fn id(&self) -> &'static str {
        "system_battery"
    }

    fn priority(&self) -> u32 {
        BATTERY_PRIORITY
    }

    fn size(&self) -> (i32, i32) {
        (CAPSULE_WIDTH, CAPSULE_HEIGHT)
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        let widgets = self.widgets.clone();
        let state = self.state.clone();
        let ctx = ctx.clone();
        let reader = self.reader.clone();
        let reader_on_change = reader.clone();

        spawn_poller(
            "island-battery",
            BATTERY_POLL_INTERVAL,
            move || reader.battery(),
            move |reading| {
                let Some(reading) = reading else {
                    return;
                };
                let source = if reader_on_change.ac_online() {
                    common::enums::PowerSource::Ac
                } else {
                    common::enums::PowerSource::Battery
                };
                let notice = state.borrow_mut().observe(&reading, source);
                let title = match notice {
                    Some(BatteryNotice::ChargingStarted) => trans("island.charging"),
                    Some(BatteryNotice::LowBattery) => trans("island.low_battery"),
                    None => return,
                };
                widgets.update_all("battery", &title, &format!("{}%", reading.percentage()));
                ctx.override_show_for(BATTERY_SHOW_DURATION);
                ctx.tick();
            },
        );

        self.widgets.container.clone().upcast()
    }
}
