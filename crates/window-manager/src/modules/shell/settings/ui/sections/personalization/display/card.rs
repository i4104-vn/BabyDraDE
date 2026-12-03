use gtk4::prelude::*;
use services::i18n::trans;

use super::service::MonitorInfo;

#[derive(Clone)]
pub(super) struct MonitorCardRow {
    pub(super) container: gtk4::Box,
    pub(super) resolution: gtk4::DropDown,
    pub(super) rate: gtk4::DropDown,
    pub(super) orientation: gtk4::DropDown,
}

pub(super) fn build_monitor_card(mon: &MonitorInfo) -> MonitorCardRow {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    card.add_css_class("settings-card");
    card.add_css_class("device-card");
    card.set_hexpand(true);
    card.set_size_request(360, 240);
    card.set_halign(gtk4::Align::Start);
    card.set_valign(gtk4::Align::Start);

    let header_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    header_row.set_valign(gtk4::Align::Center);

    let icon_badge = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    icon_badge.add_css_class("blue-icon-badge-sm");
    icon_badge.set_valign(gtk4::Align::Center);
    icon_badge.set_halign(gtk4::Align::Start);
    let mon_icon = ui_kit::get_icon("video-display", 18);
    mon_icon.set_pixel_size(18);
    mon_icon.set_valign(gtk4::Align::Center);
    mon_icon.set_halign(gtk4::Align::Center);
    mon_icon.set_vexpand(true);
    icon_badge.append(&mon_icon);
    header_row.append(&icon_badge);

    let title_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    title_box.set_valign(gtk4::Align::Center);
    title_box.set_halign(gtk4::Align::Start);
    title_box.set_hexpand(true);

    let name_lbl = gtk4::Label::new(Some(&mon.name));
    name_lbl.add_css_class("settings-row-title");
    name_lbl.set_halign(gtk4::Align::Start);
    title_box.append(&name_lbl);

    let desc_text = if !mon.description.is_empty() && mon.description != mon.name {
        mon.description.clone()
    } else {
        format!("{}x{} @ {:.0}Hz", mon.width, mon.height, mon.refresh_rate)
    };
    let desc_lbl = gtk4::Label::new(Some(&desc_text));
    desc_lbl.add_css_class("settings-row-desc");
    desc_lbl.set_halign(gtk4::Align::Start);
    title_box.append(&desc_lbl);

    header_row.append(&title_box);

    let active_badge = gtk4::Label::new(Some("Connected"));
    active_badge.add_css_class("device-card-status-on");
    active_badge.set_valign(gtk4::Align::Center);
    header_row.append(&active_badge);
    card.append(&header_row);

    card.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));

    let body_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    body_box.set_valign(gtk4::Align::Fill);
    body_box.set_vexpand(true);

    let res_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    res_row.set_valign(gtk4::Align::Center);
    let res_lbl = gtk4::Label::new(Some(&trans("settings.display_resolution")));
    res_lbl.set_halign(gtk4::Align::Start);
    res_lbl.set_hexpand(true);
    res_row.append(&res_lbl);

    let res_strs: Vec<&str> = mon
        .available_resolutions
        .iter()
        .map(String::as_str)
        .collect();
    let resolution = gtk4::DropDown::new(
        Some(gtk4::StringList::new(&res_strs)),
        Option::<gtk4::Expression>::None,
    );
    resolution.add_css_class("settings-dropdown");
    resolution.set_valign(gtk4::Align::Center);
    resolution.set_halign(gtk4::Align::End);
    let current_res = format!("{}x{}", mon.width, mon.height);
    if let Some(index) = mon
        .available_resolutions
        .iter()
        .position(|value| value == &current_res)
    {
        resolution.set_selected(index as u32);
    }
    res_row.append(&resolution);
    body_box.append(&res_row);

    let rate_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    rate_row.set_valign(gtk4::Align::Center);
    let rate_lbl = gtk4::Label::new(Some(&trans("settings.display_refresh_rate")));
    rate_lbl.set_halign(gtk4::Align::Start);
    rate_lbl.set_hexpand(true);
    rate_row.append(&rate_lbl);

    let rate_strs: Vec<String> = mon
        .available_rates
        .iter()
        .map(|rate| format!("{rate:.1} Hz"))
        .collect();
    let rate_items: Vec<&str> = rate_strs.iter().map(String::as_str).collect();
    let rate = gtk4::DropDown::new(
        Some(gtk4::StringList::new(&rate_items)),
        Option::<gtk4::Expression>::None,
    );
    rate.add_css_class("settings-dropdown");
    rate.set_valign(gtk4::Align::Center);
    rate.set_halign(gtk4::Align::End);
    if let Some(index) = mon
        .available_rates
        .iter()
        .position(|value| (value - mon.refresh_rate).abs() < 0.5)
    {
        rate.set_selected(index as u32);
    }
    rate_row.append(&rate);
    body_box.append(&rate_row);

    let orient_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    orient_row.set_valign(gtk4::Align::Center);
    let orient_lbl = gtk4::Label::new(Some(&trans("settings.display_orientation")));
    orient_lbl.set_halign(gtk4::Align::Start);
    orient_lbl.set_hexpand(true);
    orient_row.append(&orient_lbl);

    let orient_items = [
        trans("settings.orientation_normal"),
        trans("settings.orientation_left"),
        trans("settings.orientation_inverted"),
        trans("settings.orientation_right"),
    ];
    let orient_strs: Vec<&str> = orient_items.iter().map(String::as_str).collect();
    let orientation = gtk4::DropDown::new(
        Some(gtk4::StringList::new(&orient_strs)),
        Option::<gtk4::Expression>::None,
    );
    orientation.add_css_class("settings-dropdown");
    orientation.set_valign(gtk4::Align::Center);
    orientation.set_halign(gtk4::Align::End);
    let orient_index = match mon.orientation.as_str() {
        "left" => 1,
        "inverted" => 2,
        "right" => 3,
        _ => 0,
    };
    orientation.set_selected(orient_index);
    orient_row.append(&orientation);
    body_box.append(&orient_row);

    card.append(&body_box);

    MonitorCardRow {
        container: card,
        resolution,
        rate,
        orientation,
    }
}
