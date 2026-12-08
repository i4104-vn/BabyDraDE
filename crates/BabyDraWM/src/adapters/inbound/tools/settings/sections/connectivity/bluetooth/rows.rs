use super::service::{connect_device, disconnect_device, BtDevice};
use gtk4::prelude::*;
use services::i18n::trans;
use std::rc::Rc;
use std::sync::mpsc::channel;
use std::time::Duration;

fn placeholder_row(title: &str, subtitle: &str) -> gtk4::ListBoxRow {
    let row = gtk4::ListBoxRow::new();
    row.set_selectable(false);

    let box_ = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    box_.set_valign(gtk4::Align::Center);
    box_.set_halign(gtk4::Align::Center);
    box_.set_margin_top(24);
    box_.set_margin_bottom(24);

    let icon = ui_kit::get_icon("bluetooth", 18);
    icon.set_halign(gtk4::Align::Center);
    box_.append(&icon);

    let title_lbl = gtk4::Label::new(Some(title));
    title_lbl.add_css_class("settings-row-title");
    title_lbl.set_halign(gtk4::Align::Center);
    box_.append(&title_lbl);

    let subtitle_lbl = gtk4::Label::new(Some(subtitle));
    subtitle_lbl.add_css_class("settings-row-desc");
    subtitle_lbl.set_halign(gtk4::Align::Center);
    box_.append(&subtitle_lbl);

    row.set_child(Some(&box_));
    row
}

pub(super) fn render_device_list(
    list: &gtk4::ListBox,
    enabled: bool,
    loading: bool,
    devices: &[BtDevice],
    reload: Rc<dyn Fn()>,
) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    if !enabled {
        list.append(&placeholder_row(
            &trans("settings.bt_off"),
            &trans("settings.bt_off_sub"),
        ));
        return;
    }

    if loading && devices.is_empty() {
        let row = gtk4::ListBoxRow::new();
        row.set_selectable(false);
        let lbl = gtk4::Label::new(Some("Loading..."));
        lbl.add_css_class("settings-row-desc");
        lbl.set_margin_top(24);
        lbl.set_margin_bottom(24);
        row.set_child(Some(&lbl));
        list.append(&row);
        return;
    }

    if devices.is_empty() {
        list.append(&placeholder_row(
            &trans("settings.bt_no_devices"),
            &trans("settings.bt_no_devices_sub"),
        ));
        return;
    }

    for dev in devices {
        let row = gtk4::ListBoxRow::new();
        row.set_selectable(false);
        row.add_css_class("settings-card-row");

        let hbox = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
        hbox.set_margin_top(4);
        hbox.set_margin_bottom(4);
        hbox.set_margin_start(8);
        hbox.set_margin_end(8);

        let icon_badge = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        icon_badge.add_css_class("blue-icon-badge-sm");
        icon_badge.set_valign(gtk4::Align::Center);
        icon_badge.set_halign(gtk4::Align::Center);
        let icon = ui_kit::get_icon("bluetooth", 18);
        icon.set_valign(gtk4::Align::Center);
        icon.set_halign(gtk4::Align::Center);
        icon.set_vexpand(true);
        icon_badge.append(&icon);
        hbox.append(&icon_badge);

        let text_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
        text_box.set_hexpand(true);
        text_box.set_valign(gtk4::Align::Center);

        let name_lbl = gtk4::Label::new(Some(&dev.name));
        name_lbl.add_css_class("settings-row-title");
        name_lbl.set_xalign(0.0);
        name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        text_box.append(&name_lbl);

        let mac_lbl = gtk4::Label::new(Some(&dev.mac));
        mac_lbl.add_css_class("settings-row-desc");
        mac_lbl.set_xalign(0.0);
        mac_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        text_box.append(&mac_lbl);

        hbox.append(&text_box);

        if dev.connected {
            let check_badge = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
            check_badge.add_css_class("battery-badge-charging");
            check_badge.set_valign(gtk4::Align::Center);
            check_badge.append(&ui_kit::get_icon("check", 14));
            hbox.append(&check_badge);

            let btn = gtk4::Button::with_label(&trans("settings.disconnect"));
            btn.add_css_class("connect-pill-btn");
            btn.set_valign(gtk4::Align::Center);
            let mac = dev.mac.clone();
            let reload_c = Rc::clone(&reload);
            btn.connect_clicked(move |_| {
                let (tx, rx) = channel::<bool>();
                let mac_c = mac.clone();
                let _ = common::threading::spawn_named("babydra-bt-disconnect", move || {
                    let _ = tx.send(disconnect_device(&mac_c));
                });
                let reload_cb = Rc::clone(&reload_c);
                glib::timeout_add_local(Duration::from_millis(60), move || {
                    if rx.try_recv().is_ok() {
                        reload_cb();
                        glib::ControlFlow::Break
                    } else {
                        glib::ControlFlow::Continue
                    }
                });
            });
            hbox.append(&btn);
        } else {
            let btn = gtk4::Button::with_label(&trans("settings.connect"));
            btn.add_css_class("suggested-action");
            btn.set_valign(gtk4::Align::Center);
            let mac = dev.mac.clone();
            let reload_c = Rc::clone(&reload);
            btn.connect_clicked(move |_| {
                let (tx, rx) = channel::<bool>();
                let mac_c = mac.clone();
                let _ = common::threading::spawn_named("babydra-bt-connect", move || {
                    let _ = tx.send(connect_device(&mac_c));
                });
                let reload_cb = Rc::clone(&reload_c);
                glib::timeout_add_local(Duration::from_millis(60), move || {
                    if rx.try_recv().is_ok() {
                        reload_cb();
                        glib::ControlFlow::Break
                    } else {
                        glib::ControlFlow::Continue
                    }
                });
            });
            hbox.append(&btn);
        }

        row.set_child(Some(&hbox));
        list.append(&row);
    }
}
