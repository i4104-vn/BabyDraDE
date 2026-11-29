use std::rc::Rc;

use gtk4::prelude::*;
use ui_kit::components::{create_color_btn, create_popover, ColorButtonContext};

pub use crate::control::control_center::sections::{header, toggle_grid};
pub use device::{backlight, clean, storage, volume};
pub use network::{bluetooth, vpn, wifi};

mod device;
mod network;

pub(super) struct PopoverTileContext {
    pub icon_name: &'static str,
    pub initial_color: &'static str,
    pub active: bool,
    pub popover_css_class: &'static str,
    pub setup_popover: fn(&gtk4::Popover),
    pub on_popover_toggled: Option<Rc<dyn Fn(bool) + 'static>>,
}

/// Builds a square tile that pops up its configured popover and reports open/closed state.
pub(super) fn create_popover_tile(context: PopoverTileContext) -> gtk4::Button {
    let btn = create_color_btn(ColorButtonContext {
        icon_name: context.icon_name,
        size: 18,
        color: context.initial_color,
        classes: &["control-square-tile"],
        tooltip: None,
        on_click: || {},
    });
    btn.set_size_request(56, 56);
    btn.set_halign(gtk4::Align::Center);
    btn.set_valign(gtk4::Align::Center);
    if context.active {
        btn.add_css_class("active");
    }

    let popover = create_popover(&btn, gtk4::PositionType::Bottom, context.popover_css_class);
    popover.set_halign(gtk4::Align::End);
    popover.set_offset(0, 8);
    (context.setup_popover)(&popover);

    let popover_c = popover.clone();
    let on_toggled_c = context.on_popover_toggled.clone();
    btn.connect_clicked(move |_| {
        popover_c.set_position(gtk4::PositionType::Bottom);
        popover_c.set_halign(gtk4::Align::End);
        popover_c.set_offset(0, 8);
        popover_c.popup();
        if let Some(ref cb) = on_toggled_c {
            cb(true);
        }
    });

    popover.connect_closed(move |_| {
        if let Some(ref cb) = context.on_popover_toggled {
            cb(false);
        }
    });

    btn
}
