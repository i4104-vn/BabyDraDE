use crate::modules::shell::settings::models::SystemInfo;
use gtk4::prelude::*;
use services::i18n::trans;

pub(crate) fn build_about(info: &SystemInfo) -> gtk4::Widget {
    let section = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    section.add_css_class("settings-about-section");

    let title = gtk4::Label::new(Some(&trans("settings.about_title")));
    title.add_css_class("settings-page-title");
    title.set_xalign(0.0);
    section.append(&title);

    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    card.add_css_class("settings-card");
    card.add_css_class("settings-about-card");

    let brand = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    brand.add_css_class("settings-about-brand");

    let logo = ui_kit::get_logo_png(56);
    brand.append(&logo);

    let name_block = gtk4::Box::new(gtk4::Orientation::Vertical, 4);

    let name = gtk4::Label::new(Some(&info.os_name));
    name.add_css_class("settings-about-name");
    name.set_xalign(0.0);
    name_block.append(&name);

    let version_text = format!("BabyDra {} • {}", info.version, info.kernel);
    let version = gtk4::Label::new(Some(&version_text));
    version.add_css_class("settings-about-version");
    version.set_xalign(0.0);
    name_block.append(&version);

    let hostname = gtk4::Label::new(Some(&info.hostname));
    hostname.add_css_class("settings-about-meta");
    hostname.set_xalign(0.0);
    name_block.append(&hostname);

    brand.append(&name_block);
    card.append(&brand);

    let kernel_text = format!("{}: {}", trans("settings.spec_kernel"), info.kernel);
    let kernel_label = gtk4::Label::new(Some(&kernel_text));
    kernel_label.add_css_class("settings-about-meta");
    kernel_label.set_xalign(0.0);
    card.append(&kernel_label);

    let uptime_pill = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    uptime_pill.add_css_class("settings-uptime-badge");
    uptime_pill.set_halign(gtk4::Align::End);
    let uptime_icon = ui_kit::get_icon("refresh", 14);
    uptime_pill.append(&uptime_icon);
    let uptime_text = trans("settings.up_time").replace("{}", &info.uptime);
    let uptime_label = gtk4::Label::new(Some(&uptime_text));
    uptime_label.add_css_class("settings-uptime-text");
    uptime_pill.append(&uptime_label);
    card.append(&uptime_pill);

    section.append(&card);

    section.upcast()
}
