use super::indicators::{create_battery_w, create_network_widget};
use crate::application::ports::TopbarReadPort;
use crate::application::queries::TopbarPreload;
use gtk4::prelude::*;
use std::sync::Arc;
use ui_kit::icons::get_icon;

pub fn build_status_row(
    preload: &TopbarPreload,
    reader: Arc<dyn TopbarReadPort>,
) -> (
    gtk4::Box,
    gtk4::Button,
    gtk4::Label,
    gtk4::Image,
    gtk4::Box,
    gtk4::Image,
    Option<gtk4::DrawingArea>,
) {
    let status_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    status_box.add_css_class("status-indicators-box");

    let status_button = gtk4::Button::new();
    status_button.add_css_class("panel-status-btn");

    let inner_layout = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);

    let vpn_icon = get_icon("shield", 14);
    vpn_icon.add_css_class("status-icon");
    vpn_icon.set_visible(preload.vpn_active);

    let net_container = create_network_widget(&preload.active_network, reader.clone());
    net_container.add_css_class("status-icon");

    let vol_icon = if preload.volume.muted() {
        get_icon("volume-mute", 14)
    } else {
        get_icon("volume", 14)
    };
    vol_icon.add_css_class("status-icon");

    inner_layout.append(&vpn_icon);
    inner_layout.append(&net_container);
    inner_layout.append(&vol_icon);

    let monitor_icon =
        super::super::system_monitor::create_monitor_icon(preload.monitor, reader.clone());
    monitor_icon.add_css_class("status-icon");
    inner_layout.append(&monitor_icon);

    let bat_widget = create_battery_w(preload.battery.clone(), reader);
    if let Some(ref bat_area) = bat_widget {
        bat_area.add_css_class("status-icon");
        inner_layout.append(bat_area);
    }

    status_button.set_child(Some(&inner_layout));

    let separator = gtk4::Label::new(Some("│"));
    separator.add_css_class("capsule-separator");

    (
        status_box,
        status_button,
        separator,
        vol_icon,
        net_container,
        vpn_icon,
        bat_widget,
    )
}
