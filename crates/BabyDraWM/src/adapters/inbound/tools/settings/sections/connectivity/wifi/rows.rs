use super::actions::build_network_action_widget;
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

    let action_btn = build_network_action_widget(
        net,
        &click_box,
        pw_bar,
        pw_entry,
        pending_ssid,
        on_reload,
        wifi,
    );
    box_row.append(&action_btn);

    row.set_child(Some(&box_row));
    row
}
