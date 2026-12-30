use super::session::LockState;
use animation::gtk::GpuLayerBox;
use common::constants::lock::{LOCK_BLACK_BATTERY_POLL_INTERVAL, LOCK_BLACK_CLOCK_OPACITY};
use common::enums::BatteryRefreshMode;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;
use ui_kit::drawing::draw_cairo_battery;

pub(in crate::adapters::inbound::lock) struct BlackScreen {
    pub(in crate::adapters::inbound::lock) screen: GpuLayerBox,
    pub(in crate::adapters::inbound::lock) height: i32,
    pub(super) clock: gtk4::Label,
    pub(super) date: gtk4::Label,
    pub(super) battery_box: gtk4::Box,
    pub(super) battery_area: gtk4::DrawingArea,
    pub(super) battery_label: gtk4::Label,
    pub(super) battery_cache: Rc<RefCell<Option<(u8, bool)>>>,
}

pub(super) fn format_black_date(date: &chrono::NaiveDateTime) -> String {
    date.format("%A, %B %d, %Y").to_string()
}

pub(in crate::adapters::inbound::lock) fn build_black_screen(
    cava_area: Option<gtk4::DrawingArea>,
    screen_height: i32,
) -> BlackScreen {
    let screen_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    screen_box.add_css_class("lock-black-screen");
    screen_box.set_hexpand(true);
    screen_box.set_vexpand(true);
    screen_box.set_halign(gtk4::Align::Fill);
    screen_box.set_valign(gtk4::Align::Fill);

    let overlay = gtk4::Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);
    let overlay_base = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    overlay_base.set_hexpand(true);
    overlay_base.set_vexpand(true);
    overlay.set_child(Some(&overlay_base));

    if let Some(cava_area) = cava_area {
        overlay.add_overlay(&cava_area);
    }

    let battery_cache: Rc<RefCell<Option<(u8, bool)>>> = Rc::new(RefCell::new(None));
    let battery_area = gtk4::DrawingArea::new();
    battery_area.set_size_request(48, 28);
    battery_area.set_halign(gtk4::Align::Center);
    battery_area.set_valign(gtk4::Align::Center);
    battery_area.set_can_focus(false);
    {
        let draw_cache = battery_cache.clone();
        battery_area.set_draw_func(move |_, cr, width, height| {
            if let Some((percentage, charging)) = *draw_cache.borrow() {
                draw_cairo_battery(
                    cr,
                    f64::from(width),
                    f64::from(height),
                    u32::from(percentage),
                    charging,
                    true,
                );
            }
        });
    }

    let battery_label = gtk4::Label::new(None);
    battery_label.add_css_class("lock-black-battery");
    battery_label.set_halign(gtk4::Align::Center);
    battery_label.set_valign(gtk4::Align::Center);

    let battery_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    battery_box.set_halign(gtk4::Align::Center);
    battery_box.set_visible(false);
    battery_box.set_opacity(LOCK_BLACK_CLOCK_OPACITY);
    battery_box.append(&battery_area);
    battery_box.append(&battery_label);

    let clock = gtk4::Label::new(None);
    clock.add_css_class("lock-black-clock");
    clock.set_halign(gtk4::Align::Center);

    let date = gtk4::Label::new(None);
    date.add_css_class("lock-black-date");
    date.set_halign(gtk4::Align::Center);

    let center_column = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    center_column.set_halign(gtk4::Align::Center);
    center_column.set_valign(gtk4::Align::Center);
    center_column.set_opacity(LOCK_BLACK_CLOCK_OPACITY);
    center_column.append(&clock);
    center_column.append(&date);
    center_column.append(&battery_box);
    overlay.add_overlay(&center_column);

    screen_box.append(&overlay);

    let screen = GpuLayerBox::new(&screen_box);
    screen.set_hexpand(true);
    screen.set_vexpand(true);
    screen.set_halign(gtk4::Align::Fill);
    screen.set_valign(gtk4::Align::Fill);
    screen.set_visible(false);

    BlackScreen {
        screen,
        height: screen_height,
        clock,
        date,
        battery_box,
        battery_area,
        battery_label,
        battery_cache,
    }
}

impl LockState {
    pub(super) fn refresh_battery(&self, mode: BatteryRefreshMode) {
        let force = matches!(mode, BatteryRefreshMode::Force);
        let due = {
            let mut inner = self.inner.borrow_mut();
            if force || inner.last_battery_at.elapsed() >= LOCK_BLACK_BATTERY_POLL_INTERVAL {
                inner.last_battery_at = Instant::now();
                true
            } else {
                false
            }
        };
        if !due {
            return;
        }

        let reading = self
            .battery_reader
            .borrow_mut()
            .read()
            .map(|info| (info.capacity, info.is_charging));
        *self.black_battery_cache.borrow_mut() = reading;
        match reading {
            Some((percentage, _)) => {
                self.black_battery_label.set_text(&format!("{percentage}%"));
                self.black_battery_box.set_visible(true);
                self.black_battery_area.queue_draw();
            }
            None => self.black_battery_box.set_visible(false),
        }
    }

    pub(super) fn update_black_clock(&self) {
        let now = chrono::Local::now();
        self.black_clock.set_text(&now.format("%H:%M").to_string());
        self.black_date
            .set_text(&format_black_date(&now.naive_local()));
    }
}
