use gtk4::prelude::*;
use services::i18n::trans;

pub(super) fn build_saver_section() -> gtk4::Box {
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
