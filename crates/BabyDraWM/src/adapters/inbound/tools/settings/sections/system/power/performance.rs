use super::battery::{Profile, ProfileExt};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

pub(super) fn get_cpu_frequency() -> Option<(f64, String)> {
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
            concat!(
                ".cpu-badge {{ background-color: rgba({r}, {g}, {b}, 0.18); ",
                "border: 1px solid rgba({r}, {g}, {b}, 0.35); ",
                "color: rgb({r}, {g}, {b}); border-radius: 9999px; ",
                "padding: 3px 10px; font-size: 9px; font-weight: 600; }}",
            ),
            r = r,
            g = g,
            b = b,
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

pub(super) fn build_performance_section(active_profile_val: gtk4::Label) -> gtk4::Box {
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

    let saver_btn = create_profile_button(
        "settings.power_saver",
        "settings.power_saver_desc",
        "refresh",
    );
    let balanced_btn = create_profile_button(
        "settings.power_balanced",
        "settings.power_balanced_desc",
        "settings",
    );
    let high_btn = create_profile_button(
        "settings.power_high",
        "settings.power_high_desc",
        "settings",
    );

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
    options_box.append(&ui_kit::components::wrap_with_spotlight(
        &balanced_btn,
        14.0,
    ));
    options_box.append(&ui_kit::components::wrap_with_spotlight(&high_btn, 14.0));

    section.append(&header);
    section.append(&desc);
    section.append(&options_box);
    section
}
