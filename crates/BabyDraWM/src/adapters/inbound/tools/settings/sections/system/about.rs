use crate::adapters::inbound::tools::settings::models::SystemInfo;
use crate::adapters::inbound::tools::settings::ui;
use gtk4::prelude::*;
use services::i18n::trans;

fn build_hero_card(info: &SystemInfo) -> gtk4::Overlay {
    let hero_card = gtk4::Box::new(gtk4::Orientation::Horizontal, 24);
    hero_card.add_css_class("glass-panel");
    hero_card.set_valign(gtk4::Align::Start);

    let logo_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    logo_box.set_valign(gtk4::Align::Center);
    logo_box.set_size_request(100, 100);
    let logo_img = ui_kit::get_logo_png(100);
    logo_img.set_valign(gtk4::Align::Center);
    logo_img.set_halign(gtk4::Align::Center);
    logo_box.append(&logo_img);
    hero_card.append(&logo_box);

    let version_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    version_box.set_valign(gtk4::Align::Center);
    version_box.set_hexpand(true);

    let version_title = gtk4::Label::new(Some(&info.os_name));
    version_title.add_css_class("hero-hostname");
    version_title.set_xalign(0.0);
    version_box.append(&version_title);

    let version_info = gtk4::Label::new(Some(&format!("BabyDra v{} • Arch Linux", info.version)));
    version_info.add_css_class("hero-subtitle");
    version_info.set_xalign(0.0);
    version_box.append(&version_info);

    let host_label = gtk4::Label::new(Some(&info.hostname));
    host_label.add_css_class("hero-subtitle");
    host_label.set_xalign(0.0);
    version_box.append(&host_label);

    let sub_label = gtk4::Label::new(Some(&format!(
        "{} ({}) • {}: {}",
        info.os_name,
        info.architecture,
        trans("settings.spec_kernel"),
        info.kernel
    )));
    sub_label.add_css_class("settings-row-desc");
    sub_label.set_xalign(0.0);
    version_box.append(&sub_label);

    let uptime_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    uptime_box.add_css_class("hero-uptime-badge");
    uptime_box.set_valign(gtk4::Align::Start);
    uptime_box.set_halign(gtk4::Align::End);
    uptime_box.set_margin_top(4);

    let clock_icon = ui_kit::get_icon("refresh", 16);
    clock_icon.set_pixel_size(16);
    clock_icon.set_valign(gtk4::Align::Center);
    uptime_box.append(&clock_icon);

    let uptime_text = trans("settings.up_time").replace("{}", &info.uptime);
    let uptime_lbl = gtk4::Label::new(Some(&uptime_text));
    uptime_lbl.add_css_class("hero-uptime-label");
    uptime_lbl.set_valign(gtk4::Align::Center);
    uptime_box.append(&uptime_lbl);

    hero_card.append(&version_box);
    hero_card.append(&uptime_box);
    ui_kit::components::wrap_with_spotlight(&hero_card, 16.0)
}

fn build_donate_card() -> gtk4::Overlay {
    let donate_card = gtk4::Box::new(gtk4::Orientation::Horizontal, 24);
    donate_card.add_css_class("glass-panel");
    donate_card.add_css_class("about-donate-card");
    donate_card.set_valign(gtk4::Align::Start);

    let qr_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    qr_box.set_valign(gtk4::Align::Center);
    qr_box.set_halign(gtk4::Align::Center);
    qr_box.add_css_class("qr-code-box");

    let qr_size = 140;
    let qr_img = ui_kit::icons::get_icon_from_svg(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/resources/settings/qr.svg"
        )),
        qr_size,
    );
    qr_img.set_pixel_size(qr_size);
    qr_img.set_valign(gtk4::Align::Center);
    qr_img.set_halign(gtk4::Align::Center);
    qr_img.set_tooltip_text(Some(&trans("settings.about_qr_alt")));
    qr_box.append(&qr_img);
    donate_card.append(&qr_box);

    let donate_info = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    donate_info.set_valign(gtk4::Align::Center);
    donate_info.set_hexpand(true);

    let donate_title = gtk4::Label::new(Some(&trans("settings.about_donate_title")));
    donate_title.add_css_class("hero-hostname");
    donate_title.set_xalign(0.0);
    donate_info.append(&donate_title);

    let donate_desc = gtk4::Label::new(Some(&trans("settings.about_donate_desc")));
    donate_desc.add_css_class("hero-subtitle");
    donate_desc.set_xalign(0.0);
    donate_info.append(&donate_desc);

    donate_card.append(&donate_info);
    ui_kit::components::wrap_with_spotlight(&donate_card, 16.0)
}

pub(crate) fn build_about(info: &SystemInfo) -> gtk4::Widget {
    let section = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    section.add_css_class("settings-about-section");

    let page_title = ui::page_title(&trans("settings.about_title"));
    page_title.set_xalign(0.0);
    page_title.set_margin_bottom(4);
    section.append(&page_title);
    section.append(&build_hero_card(info));

    let donate_label = gtk4::Label::new(Some(&trans("settings.about_donate_title")));
    donate_label.add_css_class("settings-row-desc");
    donate_label.set_xalign(0.0);
    donate_label.set_margin_start(4);
    donate_label.set_margin_top(4);
    section.append(&donate_label);
    section.append(&build_donate_card());

    section.upcast()
}
