use super::modal::{attach_panel_lifecycle, WindowSlot};
use super::modules::{backlight, storage, volume};
use super::sections::header::create_header_row;
use super::sections::toggle_grid::create_cc_grid;
use crate::adapters::inbound::topbar::control::{build_panel_window, PanelWindowContext};
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use gtk4::prelude::*;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::components::wrap_with_spotlight;

pub fn setup_click_outside_dismiss(win: &gtk4::ApplicationWindow, target: &gtk4::Box) {
    let click = gtk4::GestureClick::new();
    let win_c = win.clone();
    let target_c = target.clone();
    click.connect_pressed(move |_, _, x, y| {
        let (bx, by) = target_c
            .translate_coordinates(&win_c, 0.0, 0.0)
            .unwrap_or((0.0, 0.0));
        let w = f64::from(target_c.width());
        let h = f64::from(target_c.height());
        if x < bx || x > bx + w || y < by || y > by + h {
            win_c.close();
        }
    });
    win.add_controller(click);

    let escape = gtk4::EventControllerKey::new();
    let win_esc = win.clone();
    escape.connect_key_pressed(move |_, key, _, _| {
        if key == gtk4::gdk::Key::Escape {
            win_esc.close();
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    win.add_controller(escape);
}

fn build_control_center(
    app: &gtk4::Application,
) -> (
    gtk4::ApplicationWindow,
    gtk4::Box,
    gtk4::Box,
    animation::gtk::GpuLayerBox,
) {
    build_panel_window(
        app,
        PanelWindowContext {
            title: "BabyDraDE Control Center",
            namespace: "babydra-control-center",
            window_css_class: "control-center-window",
            blur_css_class: "control-center-blur-host",
            box_css_class: "control-center-box",
            spacing: 14,
            width: 360,
            height: 480,
        },
    )
}

fn rebuild_cc_contents(
    main_box: &gtk4::Box,
    on_popover_toggled: Option<Rc<dyn Fn(bool) + 'static>>,
    vol_icon: gtk4::Image,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) {
    while let Some(child) = main_box.first_child() {
        main_box.remove(&child);
    }

    main_box.append(&create_header_row(commands.clone()));
    main_box.append(&create_cc_grid(
        on_popover_toggled.clone(),
        reader.clone(),
        commands.clone(),
    ));

    let volume_row = volume::create_volume_row(
        on_popover_toggled,
        vol_icon,
        reader.clone(),
        commands.clone(),
    );
    main_box.append(&wrap_with_spotlight(&volume_row, 16.0));

    let brightness_row = backlight::create_brightness(reader.clone(), commands);
    main_box.append(&wrap_with_spotlight(&brightness_row, 16.0));
    main_box.append(&storage::create_disk_list_box(reader));
}

pub fn create_cc_window(
    app: &gtk4::Application,
    control_center_window: WindowSlot,
    vol_icon: gtk4::Image,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) -> gtk4::ApplicationWindow {
    let (q_win, blur_host, main_box, motion_layer) = build_control_center(app);

    let popover_active = Rc::new(std::cell::Cell::new(false));
    let popover_active_clone = popover_active.clone();
    let q_win_weak = q_win.downgrade();

    let motion_controller = gtk4::EventControllerMotion::new();
    main_box.add_controller(motion_controller.clone());
    let motion_c = motion_controller;

    let on_popover_toggled = Rc::new(move |is_open: bool| {
        popover_active_clone.set(is_open);
        if !is_open && !motion_c.contains_pointer() {
            if let Some(win) = q_win_weak.upgrade() {
                win.close();
            }
        }
    }) as Rc<dyn Fn(bool)>;

    rebuild_cc_contents(
        &main_box,
        Some(on_popover_toggled),
        vol_icon,
        reader,
        commands,
    );

    setup_click_outside_dismiss(&q_win, &blur_host);

    let popover_active_notify = popover_active;
    q_win.connect_is_active_notify(move |win| {
        if !win.is_active() && !popover_active_notify.get() {
            win.close();
        }
    });

    attach_panel_lifecycle(&q_win, &motion_layer, control_center_window);
    q_win.present();
    q_win
}
