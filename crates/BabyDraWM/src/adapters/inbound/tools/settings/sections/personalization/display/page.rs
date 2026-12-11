use super::card::{build_monitor_card, MonitorCardRow};
use super::service::{apply_monitors, get_monitors, MonitorInfo};
use crate::adapters::inbound::tools::settings::ui;
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use tracing::warn;

/// Builds the display settings page with monitor cards and apply controls.
pub(crate) fn build_display() -> gtk4::Widget {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    main_box.set_hexpand(true);
    main_box.set_vexpand(true);
    main_box.set_valign(gtk4::Align::Fill);

    let header_row = ui::page_header(&trans("settings.displays_title"));
    let refresh_btn = ui::icon_button("refresh", &trans("settings.refresh"), 16, None);
    header_row.append(&refresh_btn);

    let save_btn = gtk4::Button::with_label(&trans("settings.save"));
    save_btn.add_css_class("suggested-action");
    save_btn.set_valign(gtk4::Align::Center);
    header_row.append(&save_btn);
    main_box.append(&header_row);

    let flow = gtk4::FlowBox::new();
    flow.set_valign(gtk4::Align::Start);
    flow.set_halign(gtk4::Align::Start);
    flow.set_min_children_per_line(1);
    flow.set_max_children_per_line(3);
    flow.set_column_spacing(12);
    flow.set_row_spacing(12);
    flow.set_homogeneous(true);
    flow.set_selection_mode(gtk4::SelectionMode::None);

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_child(Some(&flow));
    main_box.append(&scroll);

    let state: Rc<RefCell<(Vec<MonitorInfo>, Vec<MonitorCardRow>)>> =
        Rc::new(RefCell::new((Vec::new(), Vec::new())));

    let flow_c = flow.clone();
    let state_c = state.clone();
    let reload = Rc::new(move || {
        let flow_r = flow_c.clone();
        let state_r = state_c.clone();
        ui::spawn_and_poll(
            "babydra-display-list",
            get_monitors,
            std::time::Duration::from_millis(60),
            move |monitors| {
                while let Some(child) = flow_r.first_child() {
                    flow_r.remove(&child);
                }
                let mut cards = Vec::with_capacity(monitors.len());
                for monitor in &monitors {
                    let row = build_monitor_card(monitor);
                    let overlay = ui_kit::components::wrap_with_spotlight(&row.container, 16.0);
                    flow_r.insert(&overlay, -1);
                    cards.push(row);
                }
                *state_r.borrow_mut() = (monitors, cards);
            },
        );
    });

    reload();

    let refresh_c = reload.clone();
    refresh_btn.connect_clicked(move |_| refresh_c());

    let state_s = state.clone();
    let reload_s = reload.clone();
    save_btn.connect_clicked(move |btn| {
        let (monitors, cards) = state_s.borrow().clone();
        let mut updated = monitors.clone();
        for (monitor, row) in updated.iter_mut().zip(&cards) {
            if let Some(resolution) = monitor
                .available_resolutions
                .get(row.resolution.selected() as usize)
            {
                let mut parts = resolution.split('x');
                if let (Some(width), Some(height)) = (
                    parts.next().and_then(|part| part.parse::<u32>().ok()),
                    parts.next().and_then(|part| part.parse::<u32>().ok()),
                ) {
                    monitor.width = width;
                    monitor.height = height;
                }
            }
            if let Some(&rate) = monitor.available_rates.get(row.rate.selected() as usize) {
                monitor.refresh_rate = rate;
            }
            monitor.orientation = match row.orientation.selected() {
                1 => "left",
                2 => "inverted",
                3 => "right",
                _ => "normal",
            }
            .to_string();
        }

        btn.set_sensitive(false);
        let btn_c = btn.clone();
        let reload_c = reload_s.clone();
        ui::spawn_and_poll(
            "babydra-display-apply",
            move || apply_monitors(&updated),
            std::time::Duration::from_millis(60),
            move |result| {
                if let Err(err) = result {
                    warn!("failed to apply display settings: {err}");
                }
                btn_c.set_sensitive(true);
                reload_c();
            },
        );
    });

    main_box.upcast()
}
