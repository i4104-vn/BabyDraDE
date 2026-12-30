use crate::application::ports::TopbarReadPort;
use crate::domain::topbar::ProcessUsage;
use common::constants::topbar::BYTES_PER_MIB;
use common::protocol::ActiveWindowInfo;
use gtk4::prelude::*;
use gtk4::{Box, Image, Label, Orientation};
use std::sync::Arc;

pub(super) fn refresh_usage_label(
    reader: &Arc<dyn TopbarReadPort>,
    usage_label: &Label,
    usage_box: &Box,
    info: &ActiveWindowInfo,
) {
    let usage = info.process_id.and_then(|pid| reader.process_usage(pid));
    usage_box.set_visible(usage.is_some());
    usage_label.set_label(&usage_text(usage));
}

pub(super) fn usage_text(usage: Option<ProcessUsage>) -> String {
    match usage {
        Some(usage) => format!(
            "CPU: {:.0}% - RAM: {}",
            usage.cpu_percent,
            format_ram_bytes(usage.ram_bytes)
        ),
        None => String::new(),
    }
}

pub(super) fn format_ram_bytes(bytes: u64) -> String {
    let mib = bytes / BYTES_PER_MIB;
    if mib >= 1024 {
        format!("{:.1} GB", mib as f64 / 1024.0)
    } else {
        format!("{mib} MB")
    }
}

pub(super) fn update_app_icon(icon: &Image, app_id: &str, title: &str, process_id: Option<u32>) {
    if let Some(gicon) = ui_kit::resolve_app_gicon_for_window_pid(app_id, title, process_id) {
        icon.set_from_gicon(&gicon);
        icon.set_pixel_size(16);
        return;
    }
    icon.set_icon_name(Some("application-x-executable"));
    icon.set_pixel_size(16);
}

fn build_usage_metric(icon_name: &str, text: &str) -> Box {
    let metric = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(3)
        .valign(gtk4::Align::Center)
        .build();
    let icon = ui_kit::icons::get_icon(icon_name, 12);
    icon.set_valign(gtk4::Align::Center);
    let label = Label::new(Some(text));
    label.set_valign(gtk4::Align::Center);
    metric.append(&icon);
    metric.append(&label);
    metric
}

pub(in crate::adapters::inbound::topbar::system) fn build_window_usage_box(
    usage: Option<ProcessUsage>,
) -> Box {
    let usage_box = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(6)
        .css_classes(["app-window-usage"])
        .valign(gtk4::Align::Center)
        .build();
    let Some(usage) = usage else {
        usage_box.set_visible(false);
        return usage_box;
    };

    usage_box.append(&build_usage_metric(
        "activity",
        &format!("{:.0}%", usage.cpu_percent),
    ));
    usage_box.append(&build_usage_metric(
        "drive-harddisk",
        &format_ram_bytes(usage.ram_bytes),
    ));
    usage_box
}

#[cfg(test)]
mod tests {
    use super::usage_text;
    use crate::domain::topbar::ProcessUsage;

    #[test]
    fn usage_text_formats_cpu_and_ram() {
        assert_eq!(usage_text(None), "");
        assert_eq!(
            usage_text(Some(ProcessUsage {
                cpu_percent: 12.4,
                ram_bytes: 512 * 1024 * 1024,
            })),
            "CPU: 12% - RAM: 512 MB"
        );
        assert_eq!(
            usage_text(Some(ProcessUsage {
                cpu_percent: 3.6,
                ram_bytes: 1536 * 1024 * 1024,
            })),
            "CPU: 4% - RAM: 1.5 GB"
        );
    }
}
