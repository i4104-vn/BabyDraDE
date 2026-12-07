use crate::adapters::inbound::gtk::topbar::control::control_center::modules::bluetooth::create_bt_tile;
use crate::adapters::inbound::gtk::topbar::control::control_center::modules::clean::create_clean_tile;
use crate::adapters::inbound::gtk::topbar::control::control_center::modules::vpn::create_vpn_tile;
use crate::adapters::inbound::gtk::topbar::control::control_center::modules::wifi::create_wifi_tile;
use gtk4::prelude::*;
use std::process::Command;
use std::rc::Rc;
use ui_kit::components::create_square_tile;

fn is_night_light_active() -> bool {
    let check = |name: &str| {
        Command::new("pgrep")
            .arg("-x")
            .arg(name)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    };
    check("gammastep") || check("wl-gammarelay")
}

pub fn create_night_tile() -> gtk4::Button {
    let active = is_night_light_active();
    create_square_tile("night-light", "", active, |new_active| {
        if new_active {
            let _ = Command::new("gammastep")
                .args(["-O", "4500", "-b", "1.0:1.0"])
                .spawn();
        } else {
            let _ = Command::new("pkill").arg("-x").arg("gammastep").status();
        }
    })
}

pub fn create_dnd_tile() -> gtk4::Button {
    create_square_tile("bell-off", "", false, |_new_active| {})
}

pub fn create_cc_grid(on_popover_toggled: Option<Rc<dyn Fn(bool) + 'static>>) -> gtk4::Box {
    let main_layout = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    main_layout.add_css_class("control-center-grid");
    main_layout.set_hexpand(true);
    main_layout.set_valign(gtk4::Align::Fill);
    main_layout.set_vexpand(true);

    let left_box = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    left_box.add_css_class("control-left-toggles-box");
    left_box.set_valign(gtk4::Align::Fill);
    left_box.set_vexpand(true);

    let wifi_tile = create_wifi_tile(on_popover_toggled.clone());
    let bt_btn = create_bt_tile();

    left_box.append(&ui_kit::components::wrap_with_spotlight(&wifi_tile, 16.0));
    left_box.append(&ui_kit::components::wrap_with_spotlight(&bt_btn, 16.0));

    let right_grid = gtk4::Grid::new();
    right_grid.set_column_spacing(10);
    right_grid.set_row_spacing(10);
    right_grid.set_hexpand(true);
    right_grid.set_vexpand(true);
    right_grid.set_valign(gtk4::Align::Fill);

    let top_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    top_box.set_hexpand(true);
    top_box.set_homogeneous(true);
    top_box.set_vexpand(true);
    top_box.set_valign(gtk4::Align::Fill);

    let dnd_btn = create_dnd_tile();
    let vpn_btn = create_vpn_tile(on_popover_toggled.clone());
    top_box.append(&ui_kit::components::wrap_with_spotlight(&dnd_btn, 16.0));
    top_box.append(&ui_kit::components::wrap_with_spotlight(&vpn_btn, 16.0));
    right_grid.attach(&top_box, 0, 0, 2, 1);

    let bottom_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    bottom_box.set_hexpand(true);
    bottom_box.set_homogeneous(true);
    bottom_box.set_vexpand(true);
    bottom_box.set_valign(gtk4::Align::Fill);

    let clean_btn = create_clean_tile(on_popover_toggled);
    let night_btn = create_night_tile();

    bottom_box.append(&ui_kit::components::wrap_with_spotlight(&clean_btn, 16.0));
    bottom_box.append(&ui_kit::components::wrap_with_spotlight(&night_btn, 16.0));
    right_grid.attach(&bottom_box, 0, 1, 2, 1);

    main_layout.append(&left_box);
    main_layout.append(&right_grid);

    main_layout
}
