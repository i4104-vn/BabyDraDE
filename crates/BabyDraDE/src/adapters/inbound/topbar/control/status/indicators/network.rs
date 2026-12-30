use crate::adapters::inbound::topbar::island::services::poller::spawn_poller;
use crate::application::ports::TopbarReadPort;
use crate::domain::island::{NetworkKind, NetworkSnapshot, WifiSignalLevel};
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use ui_kit::drawing::draw_cairo_ethernet_desktop;
use ui_kit::icons::{get_icon, is_dark_mode, set_image_from_icon, wifi_icon_for_level};

type NetworkIndicatorState = (bool, bool, WifiSignalLevel);

fn snapshot_state(snapshot: &NetworkSnapshot) -> NetworkIndicatorState {
    (
        snapshot.kind() == NetworkKind::Ethernet,
        snapshot.connected(),
        snapshot.signal_level(),
    )
}

fn apply_state(
    state: NetworkIndicatorState,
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
        let icon_name = if state.1 {
            wifi_icon_for_level(state.2)
        } else {
            "wifi-off"
        };
        set_image_from_icon(wifi_icon, icon_name, 14);
        wifi_icon.set_opacity(if state.1 { 1.0 } else { 0.5 });
    }
}

pub fn create_network_widget(
    initial: &NetworkSnapshot,
    reader: Arc<dyn TopbarReadPort>,
) -> gtk4::Box {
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
            f64::from(width),
            f64::from(height),
            dark,
            conn_draw.get(),
            true,
            true,
        );
    });

    let initial_state = snapshot_state(initial);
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
        move || snapshot_state(&reader.network_snapshot()),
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
