use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

use gtk4::prelude::*;
use services::i18n::trans;
use services::system::{BatteryInfo, BatteryReader, BatteryStatus};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Profile {
    PowerSaver,
    Balanced,
    HighPerformance,
}

impl Profile {
    fn label(self) -> String {
        match self {
            Self::PowerSaver => trans("settings.power_saver"),
            Self::Balanced => trans("settings.power_balanced"),
            Self::HighPerformance => trans("settings.power_high"),
        }
    }
}

fn get_cpu_frequency() -> Option<(f64, String)> {
    let mut max_freq = 0.0;
    if let Ok(entries) = fs::read_dir("/sys/devices/system/cpu") {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.starts_with("cpu") && name[3..].chars().all(|c| c.is_ascii_digit()) {
                    let freq_path = path.join("cpufreq/scaling_cur_freq");
                    if let Ok(content) = fs::read_to_string(&freq_path) {
                        if let Ok(khz) = content.trim().parse::<f64>() {
                            let ghz = khz / 1_000_000.0;
                            if ghz > max_freq {
                                max_freq = ghz;
                            }
                        }
                    }
                }
            }
        }
    }
    if max_freq > 0.0 {
        Some((max_freq, format!("{max_freq:.2} GHz")))
    } else {
        None
    }
}

fn build_battery_graphic(percentage: u8, charging_or_ac: bool) -> gtk4::Image {
    let pct = percentage.min(100);
    let fill_width = ((74.0 * f64::from(pct)) / 100.0).max(4.0);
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

fn build_battery_card(info: Option<&BatteryInfo>, active_profile: Profile) -> (gtk4::Box, gtk4::Label) {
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
    let graphic = build_battery_graphic(pct, charging_or_ac);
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
    let is_green = info.is_none_or(|bat| {
        matches!(bat.status, BatteryStatus::Charging | BatteryStatus::Full)
    });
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
            .map(|w| format!("{w:.1} W"))
            .unwrap_or_else(|| "—".to_string());
        spec_row(&specs, 3, &trans("settings.power_energy_rate"), &draw_str);
    } else {
        spec_row(&specs, 1, &trans("settings.power_power_source"), "AC Power Adapter");
        spec_row(
            &specs,
            2,
            &trans("settings.power_system_type"),
            &trans("settings.power_desktop_mains"),
        );
        spec_row(&specs, 3, &trans("settings.power_battery_health"), "N/A (Direct AC)");
        spec_row(&specs, 4, &trans("settings.power_battery_tech"), "Direct Mains");
    }

    right_box.append(&specs);

    split_grid.attach(&left_box, 0, 0, 1, 1);
    split_grid.attach(&right_box, 1, 0, 1, 1);
    card.append(&split_grid);

    (card, active_profile_val)
}

fn build_saver_section() -> gtk4::Box {
    let section = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    section.add_css_class("glass-panel");
    section.set_hexpand(true);

    let title = gtk4::Label::new(Some(&trans("settings.power_auto_saver_title")));
    title.add_css_class("settings-section-title");
    title.set_halign(gtk4::Align::Start);

    let desc = gtk4::Label::new(Some(&trans("settings.power_auto_saver_desc")));
    desc.add_css_class("settings-row-desc");
    desc.set_halign(gtk4::Align::Start);

    let slider = ui_kit::components::SettingsSlider::new_percent_range(10, 90, 10, 30, |_| {});

    section.append(&title);
    section.append(&desc);
    section.append(&slider.container);
    section
}

fn create_profile_button(title_key: &str, subtitle_key: &str, icon_name: &str) -> gtk4::Button {
    let btn = gtk4::Button::new();
    btn.add_css_class("perf-profile-row-btn");
    btn.set_cursor_from_name(Some("pointer"));

    let col_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    col_box.set_valign(gtk4::Align::Center);
    col_box.set_halign(gtk4::Align::Center);

    let icon_badge = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    icon_badge.add_css_class("blue-icon-badge-sm");
    icon_badge.set_halign(gtk4::Align::Center);
    icon_badge.set_margin_bottom(2);
    let icon = ui_kit::get_icon(icon_name, 18);
    icon.set_hexpand(true);
    icon.set_vexpand(true);
    icon.set_halign(gtk4::Align::Center);
    icon.set_valign(gtk4::Align::Center);
    icon_badge.append(&icon);

    let t_lbl = gtk4::Label::new(Some(&trans(title_key)));
    t_lbl.add_css_class("settings-row-title");
    t_lbl.set_halign(gtk4::Align::Center);
    t_lbl.set_justify(gtk4::Justification::Center);

    let s_lbl = gtk4::Label::new(Some(&trans(subtitle_key)));
    s_lbl.add_css_class("settings-row-desc");
    s_lbl.set_halign(gtk4::Align::Center);
    s_lbl.set_justify(gtk4::Justification::Center);
    s_lbl.set_wrap(true);
    s_lbl.set_lines(2);
    s_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    col_box.append(&icon_badge);
    col_box.append(&t_lbl);
    col_box.append(&s_lbl);

    btn.set_child(Some(&col_box));
    btn
}

fn build_cpu_badge() -> Option<gtk4::Label> {
    let (ghz, freq) = get_cpu_frequency()?;
    let cpu_freq_lbl = gtk4::Label::new(Some(&freq));
    cpu_freq_lbl.set_valign(gtk4::Align::Center);

    let provider = gtk4::CssProvider::new();
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let update_color = |ghz: f64, prov: &gtk4::CssProvider| {
        let (r, g, b) = if ghz < 2.0 {
            (46, 194, 126)
        } else if ghz < 3.5 {
            (255, 152, 0)
        } else {
            (244, 67, 54)
        };
        let css = format!(
            ".cpu-badge {{ background-color: rgba({r}, {g}, {b}, 0.18); border: 1px solid rgba({r}, {g}, {b}, 0.35); color: rgb({r}, {g}, {b}); border-radius: 9999px; padding: 3px 10px; font-size: 9px; font-weight: 600; }}"
        );
        prov.load_from_data(&css);
    };
    cpu_freq_lbl.add_css_class("cpu-badge");
    update_color(ghz, &provider);

    let lbl_c = cpu_freq_lbl.clone();
    glib::timeout_add_local(std::time::Duration::from_secs(5), move || {
        if lbl_c.parent().is_none() {
            return glib::ControlFlow::Break;
        }
        if !lbl_c.is_mapped() {
            return glib::ControlFlow::Continue;
        }
        if let Some((new_ghz, new_freq)) = get_cpu_frequency() {
            lbl_c.set_text(&new_freq);
            update_color(new_ghz, &provider);
        }
        glib::ControlFlow::Continue
    });

    Some(cpu_freq_lbl)
}

fn build_performance_section(active_profile_val: gtk4::Label) -> gtk4::Box {
    let section = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    section.add_css_class("glass-panel");
    section.set_hexpand(true);
    section.set_vexpand(false);
    section.set_valign(gtk4::Align::Start);

    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let title = gtk4::Label::new(Some(&trans("settings.power_perf_profile")));
    title.add_css_class("settings-section-title");
    title.set_halign(gtk4::Align::Start);
    title.set_hexpand(true);
    header.append(&title);

    if let Some(badge) = build_cpu_badge() {
        header.append(&badge);
    }

    let desc = gtk4::Label::new(Some(&trans("settings.power_perf_desc")));
    desc.add_css_class("settings-row-desc");
    desc.set_halign(gtk4::Align::Start);

    let options_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    options_box.set_homogeneous(true);
    options_box.set_vexpand(false);
    options_box.set_valign(gtk4::Align::Start);
    options_box.set_margin_top(4);

    let saver_btn = create_profile_button("settings.power_saver", "settings.power_saver_desc", "refresh");
    let balanced_btn = create_profile_button("settings.power_balanced", "settings.power_balanced_desc", "settings");
    let high_btn = create_profile_button("settings.power_high", "settings.power_high_desc", "settings");

    high_btn.add_css_class("active");

    let buttons: Rc<RefCell<Vec<(Profile, gtk4::Button)>>> = Rc::new(RefCell::new(vec![
        (Profile::PowerSaver, saver_btn.clone()),
        (Profile::Balanced, balanced_btn.clone()),
        (Profile::HighPerformance, high_btn.clone()),
    ]));

    for (prof, btn) in buttons.borrow().iter() {
        let prof = *prof;
        let buttons_c = Rc::clone(&buttons);
        let active_val_c = active_profile_val.clone();
        btn.connect_clicked(move |_| {
            for (p, b) in buttons_c.borrow().iter() {
                if *p == prof {
                    b.add_css_class("active");
                } else {
                    b.remove_css_class("active");
                }
            }
            active_val_c.set_text(&prof.label());
        });
    }

    options_box.append(&ui_kit::components::wrap_with_spotlight(&saver_btn, 14.0));
    options_box.append(&ui_kit::components::wrap_with_spotlight(&balanced_btn, 14.0));
    options_box.append(&ui_kit::components::wrap_with_spotlight(&high_btn, 14.0));

    section.append(&header);
    section.append(&desc);
    section.append(&options_box);
    section
}

pub(crate) fn build_power() -> gtk4::Widget {
    let container = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    container.set_hexpand(true);
    container.set_vexpand(false);
    container.set_valign(gtk4::Align::Start);

    let title_lbl = gtk4::Label::new(Some(&trans("settings.power_title")));
    title_lbl.add_css_class("settings-page-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_margin_bottom(4);
    container.append(&title_lbl);

    let battery_info = BatteryReader::new().read();
    let (battery_card, active_profile_val) =
        build_battery_card(battery_info.as_ref(), Profile::HighPerformance);

    container.append(&battery_card);
    container.append(&build_saver_section());
    container.append(&build_performance_section(active_profile_val));

    container.upcast()
}
