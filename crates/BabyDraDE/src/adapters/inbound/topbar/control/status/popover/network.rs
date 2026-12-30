use crate::application::ports::TopbarReadPort;
use crate::domain::island::{format_speed, NetworkKind};
use gtk4::prelude::*;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::components::overlay::popover::tooltip::{TooltipPopover, TooltipRow};

fn speed_color_class(bytes_per_sec: f64) -> &'static str {
    match true {
        _ if bytes_per_sec > 1_048_576.0 => "speed-high",
        _ if bytes_per_sec > 102_400.0 => "speed-medium",
        _ => "speed-low",
    }
}

pub fn build_network_update(
    net_popover: &gtk4::Popover,
    reader: Arc<dyn TopbarReadPort>,
) -> Rc<dyn Fn()> {
    let net_popover_c = net_popover.clone();

    Rc::new(move || {
        let active_net = reader.active_network();
        let (rx_speed, tx_speed) = reader.network_speed();

        let rx_cls = speed_color_class(f64::from(rx_speed));
        let tx_cls = speed_color_class(f64::from(tx_speed));

        let rows = if !active_net.connected {
            vec![TooltipRow::new("Status", "Disconnected", None)]
        } else {
            let type_label = match active_net.kind {
                NetworkKind::Ethernet => "Ethernet",
                NetworkKind::Wifi => "Wi-Fi",
                NetworkKind::Disconnected => "Network",
            };
            let name_key = match active_net.kind {
                NetworkKind::Wifi => "SSID",
                _ => "Connection",
            };

            vec![
                TooltipRow::new("Type", type_label, None),
                TooltipRow::new(name_key, &active_net.name, None),
                TooltipRow::new("IP Address", &active_net.ip_address, None),
                TooltipRow::new(
                    "Download",
                    &format!("↓ {}", format_speed(f64::from(rx_speed))),
                    Some(rx_cls),
                ),
                TooltipRow::new(
                    "Upload",
                    &format!("↑ {}", format_speed(f64::from(tx_speed))),
                    Some(tx_cls),
                ),
            ]
        };

        let card = TooltipPopover::build_card("Network Connection", &rows);
        net_popover_c.set_child(Some(&card));
    })
}
