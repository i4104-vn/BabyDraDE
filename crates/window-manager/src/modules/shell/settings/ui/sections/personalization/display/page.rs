use super::card::{build_monitor_card, MonitorCardRow};
use super::service::{apply_monitors, get_monitors, MonitorInfo};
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

    let header_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_row.set_margin_bottom(4);

    let title_lbl = gtk4::Label::new(Some(&trans("settings.displays_title")));
    title_lbl.add_css_class("settings-page-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_hexpand(true);
    header_row.append(&title_lbl);

    let refresh_btn = gtk4::Button::new();
    refresh_btn.add_css_class("icon-btn");
    refresh_btn.add_css_class("circular");
    refresh_btn.set_cursor_from_name(Some("pointer"));
    refresh_btn.set_valign(gtk4::Align::Center);
    refresh_btn.set_size_request(34, 34);
    refresh_btn.set_child(Some(&ui_kit::get_icon("refresh", 16)));
    refresh_btn.set_tooltip_text(Some(&trans("settings.refresh")));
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
        let (tx, rx) = std::sync::mpsc::channel::<Vec<MonitorInfo>>();
        let _ = common::threading::spawn_named("babydra-display-list", move || {
            let _ = tx.send(get_monitors());
        });
        let flow_r = flow_c.clone();
        let state_r = state_c.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(60), move || {
            let Ok(monitors) = rx.try_recv() else {
                return glib::ControlFlow::Continue;
            };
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
            glib::ControlFlow::Break
        });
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
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        let _ = common::threading::spawn_named("babydra-display-apply", move || {
            let _ = tx.send(apply_monitors(&updated));
        });
        let btn_c = btn.clone();
        let reload_c = reload_s.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(60), move || {
            let Ok(result) = rx.try_recv() else {
                return glib::ControlFlow::Continue;
            };
            if let Err(err) = result {
                warn!("failed to apply display settings: {err}");
            }
            btn_c.set_sensitive(true);
            reload_c();
            glib::ControlFlow::Break
        });
    });

    main_box.upcast()
}
