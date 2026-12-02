// Lucian UX/UI Prompt #299 · MIT License (c) 2026 Seokwoooo · https://lucianlabs.dev/uxui-prompt/#299
use gtk4::prelude::*;
use services::i18n::trans;
use services::system::{BatteryInfo, BatteryReader, BatteryStatus};

/// Inverted from the original "usage >= 80%" warning: low remaining capacity warns.
const WARN_CAPACITY: u8 = 20;
/// Critical remaining capacity (the element's "at the limit" state).
const MAX_CAPACITY: u8 = 10;

fn text_label(text: &str, css_class: &str) -> gtk4::Label {
    let label = gtk4::Label::new(Some(text));
    label.add_css_class(css_class);
    label.set_xalign(0.0);
    label
}

fn spec_row(key: &str, value: &str) -> gtk4::Box {
    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    row.add_css_class("u299-rw");
    row.add_css_class("u299-spec");

    row.append(&text_label(&trans(key), "u299-sp-k"));

    let value_label = text_label(value, "u299-sp-v");
    value_label.set_hexpand(true);
    value_label.set_xalign(1.0);
    row.append(&value_label);

    row
}

fn header(info: Option<&BatteryInfo>) -> gtk4::Box {
    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    header.add_css_class("u299-hd");

    let titles = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    titles.add_css_class("u299-hdt");
    titles.set_hexpand(true);
    titles.append(&text_label(
        &trans("settings.power_battery_status"),
        "u299-title",
    ));

    let subline = match info {
        Some(battery) => format!("{} · {}", battery.name, battery.status),
        None => trans("settings.power_direct_ac"),
    };
    titles.append(&text_label(&subline, "u299-sub"));
    header.append(&titles);

    if let Some(battery) = info {
        let pill = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        pill.add_css_class("u299-pill");
        let state_class = match battery.status {
            BatteryStatus::Charging => "is-charging",
            BatteryStatus::Discharging => "is-discharging",
            BatteryStatus::Full => "is-full",
            BatteryStatus::NotCharging | BatteryStatus::Unknown => "is-idle",
        };
        pill.add_css_class(state_class);

        let dot = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        dot.add_css_class("u299-dot");
        dot.set_width_request(8);
        dot.set_height_request(8);
        pill.append(&dot);

        pill.append(&text_label(&battery.status.to_string(), "u299-pill-tx"));
        header.append(&pill);
    }

    header
}

fn meter_row(info: &BatteryInfo) -> gtk4::Box {
    let row = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    row.add_css_class("u299-rw");
    row.add_css_class("u299-meter");

    let top = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    top.add_css_class("u299-tp");
    top.append(&text_label(&trans("settings.power_capacity"), "u299-nm"));
    let percent = text_label(&format!("{}%", info.capacity), "u299-val");
    percent.set_xalign(1.0);
    top.append(&percent);
    row.append(&top);

    let track = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    track.add_css_class("u299-tr");
    track.set_height_request(10);
    track.set_valign(gtk4::Align::Center);

    let fill = gtk4::ProgressBar::new();
    fill.add_css_class("u299-fl");
    if info.capacity <= MAX_CAPACITY {
        fill.add_css_class("is-max");
    } else if info.capacity <= WARN_CAPACITY {
        fill.add_css_class("is-hi");
    }
    fill.set_hexpand(true);
    fill.set_fraction(f64::from(info.capacity) / 100.0);
    track.append(&fill);

    // GTK has no absolute positioning: overlays approximate the element's stacked bar pieces.
    let host = gtk4::Overlay::new();
    host.add_css_class("u299-tr-host");
    host.set_child(Some(&track));

    let marker = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    marker.add_css_class("u299-lm");
    marker.set_width_request(2);
    marker.set_height_request(16);
    marker.set_halign(gtk4::Align::End);
    marker.set_valign(gtk4::Align::Center);
    host.add_overlay(&marker);

    // Fixed right alignment replaces the element's dynamic `left: X%` tooltip.
    let percent_text =
        trans("settings.power_percent_of_total").replace("{}", &info.capacity.to_string());
    let tooltip = text_label(&percent_text, "u299-tt");
    tooltip.set_halign(gtk4::Align::End);
    tooltip.set_valign(gtk4::Align::Center);
    tooltip.set_can_target(false);
    host.add_overlay(&tooltip);

    row.append(&host);
    row
}

fn warning_strip() -> gtk4::Box {
    let strip = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    strip.add_css_class("u299-wn");

    let badge = gtk4::Label::new(Some("!"));
    badge.add_css_class("u299-badge");
    badge.set_xalign(0.5);
    badge.set_yalign(0.5);
    badge.set_width_request(16);
    badge.set_height_request(16);
    strip.append(&badge);

    let message = text_label(&trans("settings.power_low_battery"), "u299-wt");
    message.set_wrap(true);
    strip.append(&message);

    strip
}

pub(crate) fn build_power() -> gtk4::Widget {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    card.add_css_class("u299");
    card.set_width_request(340);
    card.set_height_request(340);
    card.set_halign(gtk4::Align::Center);
    card.set_valign(gtk4::Align::Start);

    let animations_enabled =
        gtk4::Settings::default().is_none_or(|settings| settings.is_gtk_enable_animations());
    if !animations_enabled {
        card.add_css_class("no-motion");
    }

    let mut reader = BatteryReader::new();
    let battery = reader.read();

    let is_warn = battery
        .as_ref()
        .is_some_and(|info| info.capacity <= WARN_CAPACITY);
    if is_warn {
        card.add_css_class("is-warn");
    }
    if battery
        .as_ref()
        .is_some_and(|info| info.capacity <= MAX_CAPACITY)
    {
        card.add_css_class("is-max");
    }

    let stack = gtk4::Overlay::new();
    stack.add_css_class("u299-stack");

    let base = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    base.add_css_class("u299-base");
    base.set_margin_start(20);
    base.set_margin_end(20);
    base.set_margin_top(22);
    base.set_margin_bottom(20);
    base.append(&header(battery.as_ref()));

    let list = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    list.add_css_class("u299-ls");
    list.set_margin_top(22);

    match battery.as_ref() {
        Some(info) => {
            list.append(&meter_row(info));
            list.append(&spec_row("settings.power_power_source", &info.name));

            let draw = info
                .power_watts
                .map_or_else(|| "—".to_string(), |watts| format!("{watts:.1} W"));
            list.append(&spec_row("settings.power_energy_rate", &draw));

            let energy = match (info.energy_now_wh, info.energy_full_wh) {
                (Some(now), Some(full)) => format!("{now:.1} / {full:.1} Wh"),
                _ => "—".to_string(),
            };
            list.append(&spec_row("settings.power_battery_health", &energy));
        }
        None => {
            let ac_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
            ac_row.add_css_class("u299-ac-row");
            let icon = ui_kit::get_icon("power", 14);
            icon.set_valign(gtk4::Align::Center);
            ac_row.append(&icon);
            let message = text_label(&trans("settings.power_direct_ac"), "u299-ac");
            message.set_wrap(true);
            ac_row.append(&message);
            list.append(&ac_row);
            list.append(&text_label(
                &trans("settings.power_ac_connected"),
                "u299-ac-sub",
            ));
        }
    }

    base.append(&list);
    stack.set_child(Some(&base));

    let strip = warning_strip();
    strip.set_halign(gtk4::Align::Fill);
    strip.set_valign(gtk4::Align::Start);
    strip.set_margin_start(10);
    strip.set_margin_end(10);
    strip.set_margin_top(10);
    strip.set_sensitive(is_warn);
    stack.add_overlay(&strip);

    card.append(&stack);
    card.upcast()
}
