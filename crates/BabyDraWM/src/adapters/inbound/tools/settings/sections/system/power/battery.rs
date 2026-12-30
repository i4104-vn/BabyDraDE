pub(super) use common::enums::{PowerProfile as Profile, PowerSource};
use gtk4::prelude::*;
use services::i18n::trans;
use services::system::{BatteryInfo, BatteryStatus};

pub(super) trait ProfileExt {
    fn label(self) -> String;
}

impl ProfileExt for Profile {
    fn label(self) -> String {
        match self {
            Self::PowerSaver => trans("settings.power_saver"),
            Self::Balanced => trans("settings.power_balanced"),
            Self::HighPerformance => trans("settings.power_high"),
        }
    }
}

fn build_battery_graphic(percentage: u8, power_source: PowerSource) -> gtk4::Image {
    let pct = percentage.min(100);
    let fill_width = ((74.0 * f64::from(pct)) / 100.0).max(4.0);
    let charging_or_ac = matches!(power_source, PowerSource::Ac);
    let fill_color = if charging_or_ac || pct > 20 {
        "#22C55E"
    } else {
        "#EF4444"
    };
    let bolt = if charging_or_ac {
        r##"<path d="M46 15L39 27h6l-2 10 8-12h-6l1-10z" fill="#FFFFFF"/>"##
    } else {
        ""
    };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="52" viewBox="0 0 96 52">
  <rect x="4" y="6" width="82" height="40" rx="8" fill="none" stroke="#E5E7EB" stroke-width="2.5"/>
  <rect x="8" y="10" width="{fill_width:.1}" height="32" rx="5" fill="{fill_color}"/>
  <rect x="88" y="18" width="4" height="16" rx="2" fill="#E5E7EB"/>
  {bolt}
</svg>"##
    );
    ui_kit::icons::get_icon_from_svg(&svg, 96)
}

fn spec_row(grid: &gtk4::Grid, row: i32, key: &str, value: &str) -> gtk4::Label {
    let key_lbl = gtk4::Label::new(Some(key));
    key_lbl.add_css_class("spec-label");
    key_lbl.set_halign(gtk4::Align::Start);

    let val_lbl = gtk4::Label::new(Some(value));
    val_lbl.add_css_class("settings-row-title");
    val_lbl.set_halign(gtk4::Align::End);
    val_lbl.set_hexpand(true);

    grid.attach(&key_lbl, 0, row, 1, 1);
    grid.attach(&val_lbl, 1, row, 1, 1);
    val_lbl
}

pub(super) fn build_battery_card(
    info: Option<&BatteryInfo>,
    active_profile: Profile,
) -> (gtk4::Box, gtk4::Label) {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    card.add_css_class("glass-panel");
    card.set_hexpand(true);

    let split_grid = gtk4::Grid::new();
    split_grid.set_column_spacing(24);
    split_grid.set_column_homogeneous(true);

    let left_box = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    left_box.set_valign(gtk4::Align::Start);

    let title_lbl = gtk4::Label::new(Some(&trans("settings.power_battery_status")));
    title_lbl.add_css_class("settings-section-title");
    title_lbl.set_halign(gtk4::Align::Start);
    left_box.append(&title_lbl);

    let left_h_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    left_h_box.set_valign(gtk4::Align::Center);

    let (pct, charging_or_ac) = match info {
        Some(bat) => (bat.capacity, bat.is_charging),
        None => (100, true),
    };
    let power_source = if charging_or_ac {
        PowerSource::Ac
    } else {
        PowerSource::Battery
    };
    let graphic = build_battery_graphic(pct, power_source);
    graphic.set_size_request(96, 52);

    let left_text_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    left_text_box.set_valign(gtk4::Align::Center);

    if let Some(bat) = info {
        let pct_lbl = gtk4::Label::new(Some(&format!("{}%", bat.capacity)));
        pct_lbl.add_css_class("hero-hostname");
        pct_lbl.set_halign(gtk4::Align::Start);

        let status_lbl = gtk4::Label::new(Some(&bat.status.to_string()));
        status_lbl.add_css_class("settings-row-title");
        status_lbl.set_halign(gtk4::Align::Start);

        left_text_box.append(&pct_lbl);
        left_text_box.append(&status_lbl);
    } else {
        let hero_lbl = gtk4::Label::new(Some(&trans("settings.power_direct_ac")));
        hero_lbl.add_css_class("settings-row-title");
        hero_lbl.set_halign(gtk4::Align::Start);

        let sub_lbl = gtk4::Label::new(Some(&trans("settings.power_ac_connected_sub")));
        sub_lbl.add_css_class("settings-row-desc");
        sub_lbl.set_halign(gtk4::Align::Start);

        left_text_box.append(&hero_lbl);
        left_text_box.append(&sub_lbl);
    }

    left_h_box.append(&graphic);
    left_h_box.append(&left_text_box);
    left_box.append(&left_h_box);

    let right_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    right_box.set_valign(gtk4::Align::Start);

    let badge_text = match info {
        Some(bat) => bat.status.to_string(),
        None => trans("settings.power_ac_badge"),
    };
    let status_badge = gtk4::Label::new(Some(&badge_text));
    status_badge.set_halign(gtk4::Align::End);
    let is_green =
        info.is_none_or(|bat| matches!(bat.status, BatteryStatus::Charging | BatteryStatus::Full));
    if is_green {
        status_badge.add_css_class("battery-badge-charging");
    } else {
        status_badge.add_css_class("battery-badge-discharging");
    }
    right_box.append(&status_badge);

    let specs = gtk4::Grid::new();
    specs.set_column_spacing(16);
    specs.set_row_spacing(6);

    let active_profile_val = spec_row(
        &specs,
        0,
        &trans("settings.power_active_profile"),
        &active_profile.label(),
    );
    if let Some(bat) = info {
        spec_row(&specs, 1, &trans("settings.power_power_source"), &bat.name);
        let energy_str = match (bat.energy_now_wh, bat.energy_full_wh) {
            (Some(now), Some(full)) => format!("{now:.1} / {full:.1} Wh"),
            _ => format!("{}%", bat.capacity),
        };
        spec_row(&specs, 2, &trans("settings.power_capacity"), &energy_str);
        let draw_str = bat
            .power_watts
            .map_or_else(|| "—".to_string(), |w| format!("{w:.1} W"));
        spec_row(&specs, 3, &trans("settings.power_energy_rate"), &draw_str);
    } else {
        spec_row(
            &specs,
            1,
            &trans("settings.power_power_source"),
            "AC Power Adapter",
        );
        spec_row(
            &specs,
            2,
            &trans("settings.power_system_type"),
            &trans("settings.power_desktop_mains"),
        );
        spec_row(
            &specs,
            3,
            &trans("settings.power_battery_health"),
            "N/A (Direct AC)",
        );
        spec_row(
            &specs,
            4,
            &trans("settings.power_battery_tech"),
            "Direct Mains",
        );
    }

    right_box.append(&specs);

    split_grid.attach(&left_box, 0, 0, 1, 1);
    split_grid.attach(&right_box, 1, 0, 1, 1);
    card.append(&split_grid);

    (card, active_profile_val)
}
