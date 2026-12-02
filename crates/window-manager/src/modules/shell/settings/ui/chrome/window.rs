use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use super::sidebar;
use crate::modules::shell::settings::models::SystemInfo;
use crate::modules::shell::settings::ui::sections;

const PANEL_WIDTH: i32 = 760;
const PANEL_MARGIN: i32 = 12;
const SLIDE_DURATION_MS: u32 = 220;

pub(crate) fn open() {
    let app = gtk4::Application::builder()
        .application_id("org.babydra.settings")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(|app| {
        ui_kit::init_theme();
        build_window(app);
    });
    let _ = app.run_with_args::<&str>(&[]);
}

fn build_window(app: &gtk4::Application) {
    let window = gtk4::ApplicationWindow::new(app);
    window.set_decorated(false);
    window.add_css_class("dismiss-layer");

    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_namespace(Some("babydra-settings"));
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
        window.set_margin(edge, 0);
    }
    window.set_exclusive_zone(-1);
    window.set_keyboard_mode(KeyboardMode::OnDemand);

    let panel = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    panel.add_css_class("settings-window");
    panel.set_width_request(PANEL_WIDTH);
    panel.set_vexpand(true);
    panel.set_margin_top(PANEL_MARGIN);
    panel.set_margin_bottom(PANEL_MARGIN);
    panel.set_margin_end(PANEL_MARGIN);

    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    content.set_hexpand(true);
    content.set_vexpand(true);

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);

    let view = gtk4::Box::new(gtk4::Orientation::Vertical, 24);
    view.add_css_class("settings-content");
    let info = SystemInfo::read();
    view.append(&sections::build_about(&info));
    view.append(&sections::build_hardware(&info));
    scroll.set_child(Some(&view));
    content.append(&scroll);

    panel.append(&sidebar::build_sidebar());
    panel.append(&content);

    let revealer = gtk4::Revealer::new();
    revealer.set_transition_type(gtk4::RevealerTransitionType::SlideLeft);
    revealer.set_transition_duration(SLIDE_DURATION_MS);
    revealer.set_reveal_child(false);
    revealer.set_halign(gtk4::Align::End);
    revealer.set_vexpand(true);
    revealer.set_child(Some(&panel));

    let closing = Rc::new(Cell::new(false));
    let app_on_revealed = app.clone();
    let closing_on_revealed = Rc::clone(&closing);
    revealer.connect_child_revealed_notify(move |rev| {
        if closing_on_revealed.get() && !rev.is_child_revealed() {
            app_on_revealed.quit();
        }
    });

    let trigger_close: Rc<dyn Fn()> = {
        let revealer = revealer.clone();
        let closing = Rc::clone(&closing);
        let app = app.clone();
        Rc::new(move || {
            if closing.replace(true) {
                return;
            }
            revealer.set_reveal_child(false);
            let app_fallback = app.clone();
            glib::timeout_add_local_once(
                std::time::Duration::from_millis(u64::from(SLIDE_DURATION_MS) + 50),
                move || app_fallback.quit(),
            );
        })
    };

    let root = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    root.set_hexpand(true);
    root.set_vexpand(true);

    let backdrop = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    backdrop.set_hexpand(true);
    backdrop.set_vexpand(true);
    let click_outside = gtk4::GestureClick::new();
    let close_on_click = Rc::clone(&trigger_close);
    click_outside.connect_pressed(move |_, _, _, _| close_on_click());
    backdrop.add_controller(click_outside);

    let key_controller = gtk4::EventControllerKey::new();
    let close_on_esc = Rc::clone(&trigger_close);
    key_controller.connect_key_pressed(move |_, key, _, _| {
        if key == gtk4::gdk::Key::Escape {
            close_on_esc();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(key_controller);

    let close_on_req = Rc::clone(&trigger_close);
    window.connect_close_request(move |_| {
        close_on_req();
        glib::Propagation::Stop
    });

    root.append(&backdrop);
    root.append(&revealer);

    window.set_child(Some(&root));
    window.present();

    let revealer_on_show = revealer.clone();
    glib::idle_add_local_once(move || {
        revealer_on_show.set_reveal_child(true);
    });
}
