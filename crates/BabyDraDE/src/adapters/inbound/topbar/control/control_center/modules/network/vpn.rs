use super::super::{create_popover_tile, PopoverTileContext};
use crate::application::ports::TopbarReadPort;
use gtk4::prelude::*;
use services::i18n::trans;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::icons::get_icon_colored;

fn setup_vpn_popover(popover: &gtk4::Popover, reader: &dyn TopbarReadPort) {
    let popover_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    popover_box.add_css_class("media-popover-box");
    popover_box.set_size_request(240, -1);
    popover_box.set_margin_start(4);
    popover_box.set_margin_end(4);

    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    header.add_css_class("media-popover-header");

    let active = reader.vpn_active();
    let icon_color = if active {
        "#10b981"
    } else {
        "rgba(255, 255, 255, 0.6)"
    };
    let icon = get_icon_colored("shield", 14, icon_color);
    let title = gtk4::Label::new(Some(&trans("vpn.title")));
    title.add_css_class("media-popover-app-name");

    header.append(&icon);
    header.append(&title);
    popover_box.append(&header);

    let status_str = if active {
        trans("control.connected")
    } else {
        trans("control.off")
    };
    let status_lbl = gtk4::Label::new(Some(&status_str));
    status_lbl.add_css_class("tile-subtitle");
    status_lbl.set_margin_top(8);
    status_lbl.set_margin_bottom(8);
    popover_box.append(&status_lbl);

    popover.set_child(Some(&popover_box));
}

pub fn create_vpn_tile(
    on_popover_toggled: Option<Rc<dyn Fn(bool) + 'static>>,
    reader: Arc<dyn TopbarReadPort>,
) -> gtk4::Button {
    let active = reader.vpn_active();
    let setup_reader = reader;
    create_popover_tile(PopoverTileContext {
        icon_name: "shield",
        initial_color: if active {
            "#ffffff"
        } else {
            "rgba(255, 255, 255, 0.8)"
        },
        active,
        popover_css_class: "vpn-popover media-popover control-popover",
        setup_popover: Rc::new(move |popover| setup_vpn_popover(popover, setup_reader.as_ref())),
        on_popover_toggled,
    })
}
