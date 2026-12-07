use crate::adapters::inbound::gtk::topbar::island::poller::spawn_poller;
use gtk4::prelude::*;
use services::system::{get_active_network_info, ActiveNetworkInfo, ActiveNetworkType};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use ui_kit::drawing::draw_cairo_ethernet_desktop;
use ui_kit::icons::{get_icon, is_dark_mode, set_image_from_icon};

fn apply_state(
    state: (bool, bool),
    eth_area: &gtk4::DrawingArea,
    wifi_icon: &gtk4::Image,
    connected: &Cell<bool>,
) {
    if state.0 {
        wifi_icon.set_visible(false);
        eth_area.set_visible(true);
        connected.set(state.1);
        eth_area.queue_draw();
    } else {
        eth_area.set_visible(false);
        wifi_icon.set_visible(true);
        set_image_from_icon(wifi_icon, "wifi", 14);
        wifi_icon.set_opacity(if state.1 { 1.0 } else { 0.5 });
    }
}

pub fn create_network_widget(initial: &ActiveNetworkInfo) -> gtk4::Box {
    let container = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    container.set_valign(gtk4::Align::Center);
    container.set_halign(gtk4::Align::Center);

    let wifi_icon = get_icon("wifi", 14);
    wifi_icon.set_valign(gtk4::Align::Center);
    wifi_icon.set_halign(gtk4::Align::Center);

    let eth_area = gtk4::DrawingArea::new();
    eth_area.set_content_width(16);
    eth_area.set_content_height(14);
    eth_area.set_valign(gtk4::Align::Center);
    eth_area.set_halign(gtk4::Align::Center);
    eth_area.set_visible(false);

    container.append(&wifi_icon);
    container.append(&eth_area);

    let is_connected_cell = Rc::new(Cell::new(true));
    let conn_draw = is_connected_cell.clone();

    eth_area.set_draw_func(move |_, cr, width, height| {
        let dark = is_dark_mode();
        draw_cairo_ethernet_desktop(
            cr,
            width as f64,
            height as f64,
            dark,
            conn_draw.get(),
            true,
            true,
        );
    });

    let initial_state = (
        initial.network_type == ActiveNetworkType::Ethernet,
        initial.is_connected,
    );
    apply_state(
        initial_state,
        &eth_area,
        &wifi_icon,
        is_connected_cell.as_ref(),
    );
    let last_state = Rc::new(Cell::new(Some(initial_state)));

    let eth_update = eth_area;
    let wifi_update = wifi_icon;
    let conn_update = is_connected_cell;
    let last_update = last_state;

    spawn_poller(
        "status-network-indicator",
        Duration::from_secs(2),
        || {
            let net = get_active_network_info();
            (
                net.network_type == ActiveNetworkType::Ethernet,
                net.is_connected,
            )
        },
        move |state| {
            if last_update.get() == Some(state) {
                return;
            }
            last_update.set(Some(state));
            apply_state(state, &eth_update, &wifi_update, conn_update.as_ref());
        },
    );

    container
}
