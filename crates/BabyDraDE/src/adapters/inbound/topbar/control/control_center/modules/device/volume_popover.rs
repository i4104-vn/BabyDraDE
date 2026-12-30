use crate::application::ports::AudioReadPort;
use gtk4::prelude::*;
use services::i18n::trans;
use std::rc::Rc;
use ui_kit::components::create_popover;
use ui_kit::components::overlay::{max_popover_height, max_popover_width, EDGE_MARGIN};
use ui_kit::icons::{get_icon, get_icon_colored};

pub(super) fn create_volume_menu_button(
    on_popover_toggled: Option<Rc<dyn Fn(bool) + 'static>>,
    reader: &dyn AudioReadPort,
) -> gtk4::Button {
    let menu_btn = gtk4::Button::new();
    menu_btn.add_css_class("slider-popover-btn");
    menu_btn.set_valign(gtk4::Align::Center);
    let menu_icon = get_icon("go-up-symbolic", 12);
    menu_btn.set_child(Some(&menu_icon));

    let popover = create_popover(&menu_btn, gtk4::PositionType::Bottom, "audio-menu-popover");
    popover.set_halign(gtk4::Align::End);
    popover.set_offset(0, 8);
    let side_padding = 8;
    let max_width =
        max_popover_width(menu_btn.upcast_ref::<gtk4::Widget>(), EDGE_MARGIN).unwrap_or(248);
    let content_width = max_width.saturating_sub(side_padding).clamp(1, 240);
    let dev_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    dev_box.set_size_request(content_width, -1);
    dev_box.set_margin_start(4);
    dev_box.set_margin_end(4);

    let title = gtk4::Label::new(Some(&trans("volume.output_devices")));
    title.add_css_class("audio-menu-section-title");
    title.set_xalign(0.0);
    dev_box.append(&title);

    let dev_name = reader
        .volume_output_name()
        .unwrap_or_else(|| "Default Audio Sink".to_string());
    let dev_item = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let dev_icon = get_icon_colored("speaker", 14, "#ffffff");
    let dev_lbl = gtk4::Label::new(Some(&dev_name));
    dev_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    dev_lbl.set_halign(gtk4::Align::Start);
    dev_lbl.set_hexpand(true);
    dev_lbl.set_width_request(1);
    let check = gtk4::Label::new(Some("✓"));
    check.add_css_class("audio-menu-item-check");

    dev_item.append(&dev_icon);
    dev_item.append(&dev_lbl);
    dev_item.append(&check);

    let dev_row = gtk4::Button::new();
    dev_row.add_css_class("audio-menu-item-btn");
    dev_row.add_css_class("active");
    dev_row.set_child(Some(&dev_item));
    dev_box.append(&dev_row);

    let scrolled = gtk4::ScrolledWindow::new();
    scrolled.set_hscrollbar_policy(gtk4::PolicyType::Never);
    scrolled.set_vscrollbar_policy(gtk4::PolicyType::Automatic);
    scrolled.set_propagate_natural_width(true);
    scrolled.set_propagate_natural_height(true);
    scrolled.set_max_content_width(max_width);
    if let Some(max_height) = max_popover_height(menu_btn.upcast_ref::<gtk4::Widget>(), EDGE_MARGIN)
    {
        scrolled.set_max_content_height(max_height);
    }
    scrolled.set_child(Some(&dev_box));
    popover.set_child(Some(&scrolled));

    let popover_c = popover.clone();
    let on_popover_toggled_c = on_popover_toggled.clone();
    let menu_btn_c = menu_btn.clone();
    menu_btn.connect_clicked(move |_| {
        if let Some(width) = max_popover_width(menu_btn_c.upcast_ref::<gtk4::Widget>(), EDGE_MARGIN)
        {
            scrolled.set_max_content_width(width.min(max_width));
            dev_box.set_size_request(width.saturating_sub(side_padding).clamp(1, 240), -1);
        }
        popover_c.set_position(gtk4::PositionType::Bottom);
        popover_c.set_halign(gtk4::Align::End);
        popover_c.set_offset(0, 8);
        popover_c.popup();
        if let Some(ref cb) = on_popover_toggled_c {
            cb(true);
        }
    });

    popover.connect_closed(move |_| {
        if let Some(ref cb) = on_popover_toggled {
            cb(false);
        }
    });

    menu_btn
}
