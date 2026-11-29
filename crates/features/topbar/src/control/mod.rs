use std::cell::RefCell;

use std::rc::Rc;

use gtk4::prelude::*;

use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

pub mod clock;

pub mod control_center;

mod layout;

pub mod status;

pub mod system_monitor;

pub mod tray;

pub(crate) struct PanelWindowContext {
    pub title: &'static str,
    pub namespace: &'static str,
    pub window_css_class: &'static str,
    pub blur_css_class: &'static str,
    pub box_css_class: &'static str,
    pub spacing: i32,
    pub width: i32,
    pub height: i32,
}

pub(crate) fn build_panel_window(
    app: &gtk4::Application,
    context: PanelWindowContext,
) -> (gtk4::ApplicationWindow, gtk4::Box, gtk4::Box) {
    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .title(context.title)
        .decorated(false)
        .build();
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_namespace(Some(context.namespace));
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Bottom, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_keyboard_mode(KeyboardMode::OnDemand);
    window.add_css_class(context.window_css_class);
    let blur_host = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    blur_host.add_css_class(context.blur_css_class);
    blur_host.set_halign(gtk4::Align::End);
    blur_host.set_valign(gtk4::Align::Start);
    blur_host.set_size_request(context.width, context.height);
    blur_host.set_margin_top(6);
    blur_host.set_margin_end(12);
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, context.spacing);
    main_box.add_css_class(context.box_css_class);
    main_box.set_vexpand(true);
    main_box.set_hexpand(true);
    blur_host.append(&main_box);
    window.set_child(Some(&blur_host));
    (window, blur_host, main_box)
}

pub fn create_right_section(
    window: &gtk4::ApplicationWindow,
    island: gtk4::Widget,
    island_open: std::rc::Rc<dyn Fn() -> bool>,
) -> gtk4::Box {
    let container = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(12)
        .halign(gtk4::Align::End)
        .valign(gtk4::Align::Center)
        .build();
    let app = window
        .application()
        .expect("Window must have an application");
    let cc_slot = Rc::new(RefCell::new(None));
    let cal_slot = Rc::new(RefCell::new(None));
    let tray = tray::TrayController::new(window);
    let status = status::create_status_icons(&app, cc_slot, cal_slot);
    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    container.append(&spacer);
    container.append(tray.widget());
    container.append(&status.widget);
    let reserved = tray.reserved_width();
    let actual = tray.compact_width();
    tray.widget().set_width_request(reserved);
    let (_, natural_w, _, _) = container.measure(gtk4::Orientation::Horizontal, -1);
    tray.widget().set_width_request(actual);
    container.set_width_request(natural_w.max(1));
    let _coordinator = layout::LayoutCoordinator::new(
        tray,
        container.clone(),
        window.clone(),
        island,
        island_open,
    );
    container
}
