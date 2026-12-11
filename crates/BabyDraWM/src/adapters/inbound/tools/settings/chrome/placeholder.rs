use crate::adapters::inbound::tools::settings::ui;
use gtk4::prelude::*;
pub(super) fn build_placeholder_page(icon: &str, title: &str, subtitle: &str) -> gtk4::Widget {
    let section = gtk4::Box::new(gtk4::Orientation::Vertical, 14);

    let heading = gtk4::Label::new(Some(title));
    heading.add_css_class("settings-page-title");
    heading.set_xalign(0.0);
    section.append(&heading);

    let card = ui::card(&["settings-placeholder-card"]);
    card.set_valign(gtk4::Align::Start);

    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    row.set_valign(gtk4::Align::Center);
    row.append(&ui_kit::get_icon(icon, 24));

    let text_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    let title_label = gtk4::Label::new(Some(title));
    title_label.add_css_class("settings-about-name");
    title_label.set_xalign(0.0);
    text_box.append(&title_label);

    let subtitle_label = gtk4::Label::new(Some(subtitle));
    subtitle_label.add_css_class("settings-about-meta");
    subtitle_label.set_xalign(0.0);
    subtitle_label.set_wrap(true);
    text_box.append(&subtitle_label);

    row.append(&text_box);
    card.append(&row);
    section.append(&card);

    section.upcast()
}
