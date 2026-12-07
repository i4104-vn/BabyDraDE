use crate::adapters::inbound::compositor::modules::shell::settings::models::SystemInfo;
use gtk4::prelude::*;
use services::i18n::trans;

fn hardware_card(icon: &str, label: &str, value: &str) -> gtk4::Overlay {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    card.add_css_class("device-card");
    card.add_css_class("settings-hardware-card");
    card.set_valign(gtk4::Align::Fill);
    card.set_hexpand(true);

    let icon_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    icon_box.add_css_class("settings-hardware-icon");
    icon_box.set_size_request(42, 42);
    icon_box.set_halign(gtk4::Align::Center);
    icon_box.set_valign(gtk4::Align::Center);
    icon_box.set_hexpand(false);
    icon_box.set_vexpand(false);
    let icon_widget = ui_kit::get_icon(icon, 22);
    icon_widget.set_pixel_size(22);
    icon_widget.set_vexpand(true);
    icon_widget.set_halign(gtk4::Align::Center);
    icon_widget.set_valign(gtk4::Align::Center);
    icon_box.append(&icon_widget);
    card.append(&icon_box);

    let label_widget = gtk4::Label::new(Some(&label.to_uppercase()));
    label_widget.add_css_class("settings-hardware-label");
    label_widget.set_halign(gtk4::Align::Center);
    card.append(&label_widget);

    let value_widget = gtk4::Label::new(Some(value));
    value_widget.add_css_class("settings-hardware-value");
    value_widget.set_halign(gtk4::Align::Center);
    value_widget.set_wrap(true);
    card.append(&value_widget);

    ui_kit::components::wrap_with_spotlight(&card, 16.0)
}

pub(crate) fn build_hardware(info: &SystemInfo) -> gtk4::Widget {
    let section = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    section.add_css_class("settings-hardware-section");

    let title = gtk4::Label::new(Some(&trans("settings.about_hardware")));
    title.add_css_class("settings-section-title");
    title.set_xalign(0.0);
    section.append(&title);

    let grid = gtk4::Grid::new();
    grid.add_css_class("settings-hardware-grid");
    grid.set_column_spacing(12);
    grid.set_row_spacing(12);
    grid.set_column_homogeneous(true);
    grid.set_row_homogeneous(true);

    let cpu = hardware_card("performance", &trans("settings.about_cpu"), &info.cpu_model);
    grid.attach(&cpu, 0, 0, 1, 1);
    let memory = hardware_card("refresh", &trans("settings.about_memory"), &info.memory);
    grid.attach(&memory, 1, 0, 1, 1);
    let graphics = hardware_card("display", &trans("settings.about_gpu"), &info.graphics);
    grid.attach(&graphics, 0, 1, 1, 1);
    let architecture = hardware_card("server", &trans("settings.about_arch"), &info.architecture);
    grid.attach(&architecture, 1, 1, 1, 1);

    section.append(&grid);

    section.upcast()
}
