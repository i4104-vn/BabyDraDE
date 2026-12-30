use super::{layout, status, tray};
use crate::adapters::inbound::topbar::TopbarHealth;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::TopbarPreload;
use animation::gtk::GpuLayerBox;
use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::components::wrap_with_spotlight;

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
) -> (gtk4::ApplicationWindow, gtk4::Box, gtk4::Box, GpuLayerBox) {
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
    blur_host.set_size_request(context.width, context.height);
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, context.spacing);
    main_box.add_css_class(context.box_css_class);
    main_box.set_vexpand(true);
    main_box.set_hexpand(true);
    blur_host.append(&wrap_with_spotlight(&main_box, 20.0));
    let motion_layer = GpuLayerBox::new(&blur_host);
    motion_layer.set_halign(gtk4::Align::End);
    motion_layer.set_valign(gtk4::Align::Start);
    motion_layer.set_margin_top(6);
    motion_layer.set_margin_end(12);
    window.set_child(Some(&motion_layer));
    (window, blur_host, main_box, motion_layer)
}

pub(crate) fn create_status_section(
    window: &gtk4::ApplicationWindow,
    preload: &TopbarPreload,
    clock: &gtk4::Button,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) -> gtk4::Box {
    let container = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(12)
        .halign(gtk4::Align::End)
        .valign(gtk4::Align::Center)
        .build();
    let Some(app) = window.application() else {
        tracing::warn!("Topbar panel window missing associated GtkApplication");
        return container;
    };
    let cc_slot = Rc::new(RefCell::new(None));
    let status = status::create_status_icons(&app, cc_slot, preload, reader, commands);
    let clock = clock.clone();
    clock.unparent();
    status.widget.append(&clock);
    container.append(&status.widget);
    container
}

pub(crate) fn attach_tray(
    container: &gtk4::Box,
    window: &gtk4::ApplicationWindow,
    island: gtk4::Stack,
    island_open: Rc<dyn Fn() -> bool>,
    health: &TopbarHealth,
    preload: &TopbarPreload,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) {
    if !health.is_healthy() {
        return;
    }

    let tray = tray::TrayController::new(
        window,
        preload,
        &preload.tray_items,
        reader.clone(),
        commands,
    );
    container.prepend(tray.widget());
    let _coordinator = layout::LayoutCoordinator::new(
        tray,
        container.clone(),
        window.clone(),
        island,
        island_open,
        reader,
    );
}
