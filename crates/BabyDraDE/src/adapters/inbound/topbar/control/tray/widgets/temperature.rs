use crate::adapters::inbound::topbar::island::services::poller::spawn_poller;
use crate::application::ports::TopbarReadPort;
use crate::domain::topbar::Temperature;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use ui_kit::overlay::popover::{TooltipAlign, TooltipPopover, TooltipRow};

fn temperature_rows(readings: &[Temperature]) -> Vec<TooltipRow> {
    if readings.is_empty() {
        return vec![TooltipRow::new("No temperature sensors", "", None)];
    }
    readings
        .iter()
        .map(|reading| TooltipRow::new(&reading.label, &format!("{:.1} °C", reading.celsius), None))
        .collect()
}

fn format_cpu_temp(temp: Option<f32>) -> String {
    temp.map(|value| format!("{value:.0}"))
        .unwrap_or_else(|| "--".to_string())
}

pub(crate) fn create_temperature_widget(
    initial_cpu: Option<f32>,
    initial_readings: &[Temperature],
    reader: Arc<dyn TopbarReadPort>,
) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("panel-tray-item-btn");
    button.set_cursor_from_name(Some("default"));

    let initial_text = format_cpu_temp(initial_cpu);
    let label = gtk4::Label::new(Some(&initial_text));
    label.add_css_class("status-text");
    button.set_child(Some(&label));

    let tooltip = Rc::new(TooltipPopover::attach_rows_aligned(
        &button,
        "Temperatures",
        &temperature_rows(initial_readings),
        TooltipAlign::Center,
    ));
    let last_text = Rc::new(RefCell::new(initial_text));
    let latest_readings = Rc::new(RefCell::new(initial_readings.to_vec()));

    {
        let tooltip = tooltip.clone();
        let latest_readings = latest_readings.clone();
        tooltip.popover.connect_show(move |popover| {
            let readings = latest_readings.borrow();
            let card = TooltipPopover::build_card("Temperatures", &temperature_rows(&readings));
            popover.set_child(Some(&card));
        });
    }

    spawn_poller(
        "tray-temperature",
        Duration::from_secs(5),
        move || (reader.cpu_temperature(), reader.temperatures()),
        move |(cpu_temp, readings)| {
            let text = format_cpu_temp(cpu_temp);
            if *last_text.borrow() != text {
                (*last_text.borrow_mut()).clone_from(&text);
                label.set_text(&text);
            }
            (*latest_readings.borrow_mut()).clone_from(&readings);
            if tooltip.popover.is_visible() {
                let card = TooltipPopover::build_card("Temperatures", &temperature_rows(&readings));
                tooltip.popover.set_child(Some(&card));
            }
        },
    );

    button
}
