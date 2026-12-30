use crate::adapters::inbound::topbar::island::services::poller::spawn_poller;
use crate::adapters::inbound::topbar::island::{
    IslandCtx, IslandFeature, NotchWidget, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use crate::application::ports::TopbarReadPort;
use crate::domain::island::ConnectedDevice;
use common::constants::island::BLUETOOTH_PRIORITY;
use common::constants::island::{BLUETOOTH_POLL_INTERVAL, BLUETOOTH_SHOW_DURATION};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

fn presentation(devices: &[ConnectedDevice]) -> (String, String) {
    match devices.first() {
        Some(device) => (
            device.name().to_string(),
            device
                .battery()
                .map(|level| format!("{level}%"))
                .unwrap_or_default(),
        ),
        None => (trans("island.disconnected"), String::new()),
    }
}

pub struct BluetoothFeature {
    widgets: NotchWidget,
    last: Rc<RefCell<Vec<ConnectedDevice>>>,
    reader: Arc<dyn TopbarReadPort>,
}

impl BluetoothFeature {
    pub fn new(initial: Vec<ConnectedDevice>, reader: Arc<dyn TopbarReadPort>) -> Self {
        let (title, value) = presentation(&initial);
        Self {
            widgets: NotchWidget::with_value("bluetooth", &title, &value),
            last: Rc::new(RefCell::new(initial)),
            reader,
        }
    }
}

impl IslandFeature for BluetoothFeature {
    fn id(&self) -> &'static str {
        "system_bluetooth"
    }

    fn priority(&self) -> u32 {
        BLUETOOTH_PRIORITY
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
            "island-bluetooth",
            BLUETOOTH_POLL_INTERVAL,
            move || reader.connected_devices(),
            move |devices: Vec<ConnectedDevice>| {
                if devices == *last.borrow() {
                    return;
                }
                (*last.borrow_mut()).clone_from(&devices);
                let (title, value) = presentation(&devices);
                widgets.update_all("bluetooth", &title, &value);
                ctx.override_show_for(BLUETOOTH_SHOW_DURATION);
                ctx.tick();
            },
        );

        self.widgets.container.clone().upcast()
    }
}
