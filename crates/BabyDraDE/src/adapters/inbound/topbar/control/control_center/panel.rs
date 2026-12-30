use crate::adapters::inbound::topbar::control::{build_panel_window, PanelWindowContext};
use gtk4::prelude::*;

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

pub(super) fn build_control_center(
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
