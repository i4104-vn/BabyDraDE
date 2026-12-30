use crate::adapters::inbound::tools::settings::ui;
use crate::application::ports::{WifiNetwork, WifiPort};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub(super) fn build_wifi_header(
    wifi_enabled: bool,
) -> (
    gtk4::Box,
    gtk4::Entry,
    gtk4::Button,
    gtk4::Label,
    gtk4::Switch,
) {
    let header_row = ui::page_header(&trans("settings.wifi_title"));

    let search_entry = gtk4::Entry::new();
    search_entry.set_placeholder_text(Some(&trans("settings.wifi_search_placeholder")));
    search_entry.add_css_class("sidebar-search-entry");
    search_entry.set_width_request(200);
    header_row.append(&search_entry);

    let refresh_btn = ui::icon_button("refresh", &trans("settings.refresh"), 16, None);
    refresh_btn.set_size_request(34, 34);
    header_row.append(&refresh_btn);

    let status_lbl = gtk4::Label::new(Some(if wifi_enabled { "On" } else { "Off" }));
    status_lbl.add_css_class("settings-row-desc");
    status_lbl.set_valign(gtk4::Align::Center);
    header_row.append(&status_lbl);

    let toggle = gtk4::Switch::new();
    toggle.set_active(wifi_enabled);
    toggle.set_valign(gtk4::Align::Center);
    toggle.set_cursor_from_name(Some("pointer"));
    header_row.append(&toggle);

    (header_row, search_entry, refresh_btn, status_lbl, toggle)
}

pub(super) fn build_password_bar() -> (gtk4::Box, gtk4::PasswordEntry, gtk4::Button, gtk4::Button) {
    let pw_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    pw_bar.add_css_class("glass-panel");
    pw_bar.set_visible(false);
    let pw_entry = gtk4::PasswordEntry::new();
    pw_entry.set_show_peek_icon(true);
    pw_entry.set_hexpand(true);
    let pw_connect_btn = gtk4::Button::with_label("Connect");
    pw_connect_btn.add_css_class("suggested-action");
    let pw_cancel_btn = gtk4::Button::with_label("Cancel");
    pw_bar.append(&pw_entry);
    pw_bar.append(&pw_connect_btn);
    pw_bar.append(&pw_cancel_btn);
    (pw_bar, pw_entry, pw_connect_btn, pw_cancel_btn)
}

pub(super) fn build_network_action_widget(
    net: &WifiNetwork,
    click_box: &gtk4::Box,
    pw_bar: &gtk4::Box,
    pw_entry: &gtk4::PasswordEntry,
    pending_ssid: &Rc<RefCell<Option<String>>>,
    on_reload: impl Fn() + Clone + 'static,
    wifi: Arc<dyn WifiPort>,
) -> gtk4::Button {
    if net.active {
        let disc_btn = gtk4::Button::new();
        disc_btn.add_css_class("flat");
        disc_btn.add_css_class("wifi-info-btn");
        disc_btn.set_valign(gtk4::Align::Center);
        disc_btn.set_cursor_from_name(Some("pointer"));
        disc_btn.set_tooltip_text(Some("Disconnect"));
        disc_btn.set_child(Some(&ui_kit::get_icon("info", 16)));
        let ssid = net.ssid.clone();
        disc_btn.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            let ssid_c = ssid.clone();
            let reload_c = on_reload.clone();
            let w = Arc::clone(&wifi);
            ui::spawn_and_poll(
                "babydra-wifi-disconnect",
                move || w.disconnect(&ssid_c),
                std::time::Duration::from_millis(50),
                move |_| reload_c(),
            );
        });
        return disc_btn;
    }

    let gesture = gtk4::GestureClick::new();
    let ssid = net.ssid.clone();
    let needs_pw = !net.saved && !net.security.is_empty() && net.security != "--";
    let pw_bar_c = pw_bar.clone();
    let pw_entry_c = pw_entry.clone();
    let pending_c = Rc::clone(pending_ssid);
    let reload = on_reload.clone();
    let wifi_gesture = Arc::clone(&wifi);
    gesture.connect_pressed(move |_, _, _, _| {
        if needs_pw {
            *pending_c.borrow_mut() = Some(ssid.clone());
            pw_entry_c.set_text("");
            pw_bar_c.set_visible(true);
            pw_entry_c.grab_focus();
            return;
        }
        let ssid_c = ssid.clone();
        let reload_c = reload.clone();
        let w = Arc::clone(&wifi_gesture);
        ui::spawn_and_poll(
            "babydra-wifi-connect",
            move || w.connect(&ssid_c, None),
            std::time::Duration::from_millis(50),
            move |_| reload_c(),
        );
    });
    click_box.add_controller(gesture);

    let info_btn = gtk4::Button::new();
    info_btn.add_css_class("flat");
    info_btn.add_css_class("wifi-info-btn");
    info_btn.set_valign(gtk4::Align::Center);
    info_btn.set_cursor_from_name(Some("pointer"));
    info_btn.set_tooltip_text(Some(&trans("settings.wifi_details")));
    info_btn.set_child(Some(&ui_kit::get_icon("info", 16)));
    if net.saved {
        let ssid_f = net.ssid.clone();
        info_btn.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            let ssid_c = ssid_f.clone();
            let reload_c = on_reload.clone();
            let w = Arc::clone(&wifi);
            ui::spawn_and_poll(
                "babydra-wifi-forget",
                move || w.forget(&ssid_c),
                std::time::Duration::from_millis(50),
                move |_| reload_c(),
            );
        });
    }
    info_btn
}
