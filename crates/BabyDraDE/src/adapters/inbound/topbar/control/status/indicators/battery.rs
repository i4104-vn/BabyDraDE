use crate::adapters::inbound::topbar::island::services::poller::spawn_poller;
use crate::application::ports::TopbarReadPort;
use crate::domain::island::BatteryReading;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use ui_kit::drawing::draw_cairo_battery;
use ui_kit::icons::is_dark_mode;

pub fn create_battery_w(
    initial: Option<BatteryReading>,
    reader: Arc<dyn TopbarReadPort>,
) -> Option<gtk4::DrawingArea> {
    let initial_info = initial?;

    let drawing_area = gtk4::DrawingArea::new();
    drawing_area.set_content_width(24);
    drawing_area.set_content_height(14);
    drawing_area.set_valign(gtk4::Align::Center);
    drawing_area.set_halign(gtk4::Align::Center);

    let info_cache = Rc::new(RefCell::new(initial_info));
    let draw_cache = info_cache.clone();

    drawing_area.set_draw_func(move |_area, cr, width, height| {
        let info = draw_cache.borrow().clone();
        let dark = is_dark_mode();
        draw_cairo_battery(
            cr,
            f64::from(width),
            f64::from(height),
            u32::from(info.percentage()),
            info.is_charging(),
            dark,
        );
    });

    let reader = reader.clone();
    let poll_cache = info_cache;
    let poll_area = drawing_area.clone();
    spawn_poller(
        "status-battery-indicator",
        Duration::from_secs(10),
        move || reader.battery(),
        move |reading| {
            let Some(info) = reading else {
                return;
            };
            let changed = *poll_cache.borrow() != info;
            if changed {
                *poll_cache.borrow_mut() = info;
                poll_area.queue_draw();
            }
        },
    );

    Some(drawing_area)
}
