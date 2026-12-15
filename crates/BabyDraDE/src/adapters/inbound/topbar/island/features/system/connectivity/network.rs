use crate::adapters::inbound::topbar::island::services::poller::spawn_poller;
use crate::adapters::inbound::topbar::island::{
    IslandCtx, IslandFeature, NotchWidget, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use crate::application::ports::TopbarReadPort;
use crate::domain::island::{NetworkKind, NetworkSnapshot};
use common::constants::island::NETWORK_PRIORITY;
use common::constants::island::{NETWORK_POLL_INTERVAL, NETWORK_SHOW_DURATION};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::icons::wifi_icon_for_level;

fn presentation(snapshot: &NetworkSnapshot) -> (&'static str, String, String) {
    if !snapshot.connected() {
        return ("wifi-off", trans("island.disconnected"), String::new());
    }
    match snapshot.kind() {
        NetworkKind::Wifi => (
            wifi_icon_for_level(snapshot.signal_level()),
            snapshot.name().to_string(),
            format!("{}%", snapshot.strength()),
        ),
        NetworkKind::Ethernet => ("ethernet", snapshot.name().to_string(), String::new()),
        NetworkKind::Disconnected => ("wifi-off", snapshot.name().to_string(), String::new()),
    }
}

pub struct NetworkFeature {
    widgets: NotchWidget,
    last: Rc<RefCell<NetworkSnapshot>>,
    reader: Arc<dyn TopbarReadPort>,
}

impl NetworkFeature {
    pub fn new(initial: NetworkSnapshot, reader: Arc<dyn TopbarReadPort>) -> Self {
        let (icon, title, value) = presentation(&initial);
        Self {
            widgets: NotchWidget::with_value(icon, &title, &value),
            last: Rc::new(RefCell::new(initial)),
            reader,
        }
    }
}

impl IslandFeature for NetworkFeature {
    fn id(&self) -> &'static str {
        "system_network"
    }

    fn priority(&self) -> u32 {
        NETWORK_PRIORITY
    }

    fn size(&self) -> (i32, i32) {
        (CAPSULE_WIDTH, CAPSULE_HEIGHT)
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        let widgets = self.widgets.clone();
        let last = self.last.clone();
        let ctx = ctx.clone();
        let reader = self.reader.clone();

        spawn_poller(
            "island-network",
            NETWORK_POLL_INTERVAL,
            move || reader.network_snapshot(),
            move |snapshot: NetworkSnapshot| {
                let previous = last.borrow().clone();
                if snapshot == previous {
                    return;
                }
                let connection_changed = snapshot.has_connection_changed_from(&previous);
                let tier_changed = snapshot.signal_level() != previous.signal_level();
                *last.borrow_mut() = snapshot.clone();
                if !connection_changed && !tier_changed {
                    return;
                }
                let (icon, title, value) = presentation(&snapshot);
                widgets.update_all(icon, &title, &value);
                if connection_changed {
                    ctx.override_show_for(NETWORK_SHOW_DURATION);
                    ctx.tick();
                }
            },
        );

        self.widgets.container.clone().upcast()
    }
}
