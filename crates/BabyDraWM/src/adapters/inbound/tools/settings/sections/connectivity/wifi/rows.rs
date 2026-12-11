use crate::adapters::inbound::tools::settings::ui;
use crate::application::ports::{WifiNetwork, WifiPort};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub(super) fn build_category_header(title: &str) -> gtk4::ListBoxRow {
    let row = gtk4::ListBoxRow::new();
    row.set_selectable(false);
    row.set_activatable(false);
    row.add_css_class("wifi-category-header-row");

    let lbl = gtk4::Label::new(Some(title));
    lbl.add_css_class("wifi-category-title");
    lbl.set_xalign(0.0);
    row.set_child(Some(&lbl));
    row
}

pub(super) fn build_network_row(
    net: &WifiNetwork,
    pw_bar: &gtk4::Box,
    pw_entry: &gtk4::PasswordEntry,
    pending_ssid: &Rc<RefCell<Option<String>>>,
    on_reload: impl Fn() + Clone + 'static,
    wifi: Arc<dyn WifiPort>,
) -> gtk4::ListBoxRow {
    let row = gtk4::ListBoxRow::new();
    row.set_selectable(false);
    row.set_activatable(false);
    row.add_css_class("settings-card-row");

    let box_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    box_row.set_margin_top(4);
    box_row.set_margin_bottom(4);
    box_row.set_margin_start(8);
    box_row.set_margin_end(8);

    let badge_overlay = gtk4::Overlay::new();
    badge_overlay.set_valign(gtk4::Align::Center);
    badge_overlay.set_halign(gtk4::Align::Start);

    let icon_badge = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    icon_badge.add_css_class("blue-icon-badge-sm");
    icon_badge.set_valign(gtk4::Align::Center);
    icon_badge.set_halign(gtk4::Align::Center);
    let wifi_icon = ui_kit::get_icon(ui_kit::wifi_icon_for_strength(net.signal), 18);
    wifi_icon.set_valign(gtk4::Align::Center);
    wifi_icon.set_halign(gtk4::Align::Center);
    wifi_icon.set_vexpand(true);
    icon_badge.append(&wifi_icon);
    badge_overlay.set_child(Some(&icon_badge));

    if !net.security.is_empty() && net.security != "--" {
        let lock_emblem = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        lock_emblem.add_css_class("wifi-lock-emblem");
        lock_emblem.set_valign(gtk4::Align::End);
        lock_emblem.set_halign(gtk4::Align::End);
        let lock_icon = ui_kit::get_icon("lock", 10);
        lock_icon.set_pixel_size(10);
        lock_icon.set_valign(gtk4::Align::Center);
        lock_icon.set_halign(gtk4::Align::Center);
        lock_emblem.append(&lock_icon);
        badge_overlay.add_overlay(&lock_emblem);
        badge_overlay.set_clip_overlay(&lock_emblem, false);
    }

    let text_col = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    text_col.set_hexpand(true);
    text_col.set_valign(gtk4::Align::Center);

    let title_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    title_row.set_valign(gtk4::Align::Center);

    let ssid_lbl = gtk4::Label::new(Some(&net.ssid));
    ssid_lbl.add_css_class("settings-row-title");
    ssid_lbl.set_xalign(0.0);
    ssid_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    title_row.append(&ssid_lbl);

    if net.active {
        let badge = gtk4::Label::new(Some("Connected"));
        badge.add_css_class("wifi-connected-badge");
        badge.set_valign(gtk4::Align::Center);
        title_row.append(&badge);
    }
    text_col.append(&title_row);

    let sec = if net.security.is_empty() || net.security == "--" {
        "Open".to_string()
    } else {
        net.security.clone()
    };
    let sub_text = if net.active {
        format!(
            "{} • {}% • {sec}",
            trans("settings.wifi_connected"),
            net.signal
        )
    } else if net.saved {
        format!("{} • {}% • {sec}", trans("settings.wifi_saved"), net.signal)
    } else {
        format!("Signal: {}% • {sec}", net.signal)
    };
    let sub_lbl = gtk4::Label::new(Some(&sub_text));
    sub_lbl.add_css_class("settings-row-desc");
    sub_lbl.set_xalign(0.0);
    text_col.append(&sub_lbl);

    let click_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    click_box.set_hexpand(true);
    click_box.set_cursor_from_name(Some("pointer"));
    click_box.append(&badge_overlay);
    click_box.append(&text_col);
    box_row.append(&click_box);

    if net.active {
        let disc_btn = gtk4::Button::new();
        disc_btn.add_css_class("flat");
        disc_btn.add_css_class("wifi-info-btn");
        disc_btn.set_valign(gtk4::Align::Center);
        disc_btn.set_cursor_from_name(Some("pointer"));
        disc_btn.set_tooltip_text(Some("Disconnect"));
        disc_btn.set_child(Some(&ui_kit::get_icon("info", 16)));
        let ssid = net.ssid.clone();
        let reload = on_reload.clone();
        let wifi_disc = Arc::clone(&wifi);
        disc_btn.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            let ssid_c = ssid.clone();
            let reload_c = reload.clone();
            let w = Arc::clone(&wifi_disc);
            ui::spawn_and_poll(
                "babydra-wifi-disconnect",
                move || w.disconnect(&ssid_c),
                std::time::Duration::from_millis(50),
                move |_| reload_c(),
            );
        });
        box_row.append(&disc_btn);
    } else {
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
            let reload_f = on_reload;
            let wifi_forget = Arc::clone(&wifi);
            info_btn.connect_clicked(move |btn| {
                btn.set_sensitive(false);
                let ssid_c = ssid_f.clone();
                let reload_c = reload_f.clone();
                let w = Arc::clone(&wifi_forget);
                ui::spawn_and_poll(
                    "babydra-wifi-forget",
                    move || w.forget(&ssid_c),
                    std::time::Duration::from_millis(50),
                    move |_| reload_c(),
                );
            });
        }
        box_row.append(&info_btn);
    }

    row.set_child(Some(&box_row));
    row
}
