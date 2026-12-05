pub mod bridge;
pub mod control;
pub mod island;
mod overlay;
pub mod system;

use bridge::OWNER;
use control::create_right_section;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CenterBox};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use island::DynamicIsland;
use std::cell::RefCell;
use system::LeftPill;

thread_local! {
    static DISMISS_LAYER: RefCell<Option<ApplicationWindow>> = const { RefCell::new(None) };
}

pub(crate) const PANEL_MARGIN_X: i32 = 8;
pub(crate) const PANEL_MARGIN_Y: i32 = 8;

pub fn run() {
    if std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "wayland");
    }

    let app = Application::builder()
        .application_id(OWNER)
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_startup(|_| {
        ui_kit::init_theme();
        gtk4::glib::timeout_add_local_once(std::time::Duration::ZERO, || {
            services::config::ensure_babydra_dirs();
            services::tray::start_tray_host();
        });
    });

    app.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("BabyDraDE TopBar")
            .decorated(false)
            .default_height(36)
            .build();

        window.add_css_class("panel-window");

        let dismiss_window = window.clone();
        let outside_click = gtk4::GestureClick::new();
        outside_click.connect_pressed(move |_, _, x, y| {
            island::ui::popover::dismiss_outside(dismiss_window.upcast_ref(), x, y);
            ui_kit::overlay::context_menu::dismiss_all();
        });
        window.add_controller(outside_click);

        window.init_layer_shell();
        window.set_layer(Layer::Top);
        window.set_namespace(Some("babydra-topbar"));
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Right, true);
        window.set_margin(Edge::Top, PANEL_MARGIN_Y);
        window.set_margin(Edge::Left, PANEL_MARGIN_X);
        window.set_margin(Edge::Right, PANEL_MARGIN_X);
        window.set_exclusive_zone(38);
        window.set_keyboard_mode(KeyboardMode::None);

        let center_box = CenterBox::builder()
            .css_classes(["panel-box"])
            .hexpand(true)
            .build();

        let left_stack = make_slot_stack(&build_left_skeleton());
        center_box.set_start_widget(Some(&left_stack));

        let dynamic_island = DynamicIsland::new();
        center_box.set_center_widget(Some(dynamic_island.widget()));
<<<<<<< HEAD
        let island_widget = dynamic_island.widget().clone().upcast::<gtk4::Widget>();
        let island_check = dynamic_island.clone();
        let island_open: std::rc::Rc<dyn Fn() -> bool> =
            std::rc::Rc::new(move || island_check.is_open());
        let right_section = create_right_section(&window, island_widget, island_open);
        center_box.set_end_widget(Some(&right_section));
=======

        let right_stack = make_slot_stack(&build_right_skeleton());
        center_box.set_end_widget(Some(&right_stack));
>>>>>>> refs/remotes/origin/main

        window.set_child(Some(&center_box));
        window.present();

<<<<<<< HEAD
        gtk4::glib::timeout_add_local(std::time::Duration::from_millis(1500), || {
=======
        let island_widget = dynamic_island.widget().clone().upcast::<gtk4::Widget>();
        let island_check = dynamic_island.clone();
        let island_open: std::rc::Rc<dyn Fn() -> bool> =
            std::rc::Rc::new(move || island_check.is_open());
        let window_c = window.clone();
        gtk4::glib::idle_add_local_once(move || {
            let left_pill = LeftPill::new();
            left_stack.add_named(left_pill.widget(), Some("content"));
            left_stack.set_visible_child_name("content");

            let right_section = create_right_section(&window_c, island_widget, island_open);
            right_stack.add_named(&right_section, Some("content"));
            right_stack.set_visible_child_name("content");
        });

        gtk4::glib::timeout_add_local(std::time::Duration::from_millis(250), || {
>>>>>>> refs/remotes/origin/main
            bridge::drain();
            gtk4::glib::ControlFlow::Continue
        });

        DISMISS_LAYER.with(|slot| *slot.borrow_mut() = Some(create_dismiss_layer(app)));
        ui_kit::overlay::context_menu::set_visibility_hook(|open| {
            DISMISS_LAYER.with(|slot| {
                if let Some(window) = slot.borrow().as_ref() {
                    window.set_visible(open);
                }
            });
        });
        ui_kit::overlay::context_menu::set_before_open_hook(
            overlay::dismiss_panels_and_island_popovers,
        );
    });

    app.run_with_args::<&str>(&[]);
}

fn build_skeleton_pill(width: i32) -> gtk4::Box {
    let pill = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    pill.add_css_class("topbar-skeleton");
    pill.set_size_request(width, 28);
    pill.set_valign(gtk4::Align::Center);
    pill
}

fn build_left_skeleton() -> gtk4::Box {
    let cluster = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    cluster.set_valign(gtk4::Align::Center);
    cluster.append(&build_skeleton_pill(34));
    cluster.append(&build_skeleton_pill(88));
    cluster
}

fn build_right_skeleton() -> gtk4::Box {
    let cluster = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    cluster.set_valign(gtk4::Align::Center);
    cluster.append(&build_skeleton_pill(64));
    cluster.append(&build_skeleton_pill(152));
    cluster
}

fn make_slot_stack(skeleton: &impl IsA<gtk4::Widget>) -> gtk4::Stack {
    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    stack.set_transition_duration(120);
    stack.set_hhomogeneous(false);
    stack.set_vhomogeneous(false);
    stack.add_named(skeleton, Some("skeleton"));
    stack.set_visible_child_name("skeleton");
    stack
}

fn create_dismiss_layer(app: &Application) -> ApplicationWindow {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("BabyDraDE Dismiss Layer")
        .decorated(false)
        .build();
    window.add_css_class("dismiss-layer");

    window.init_layer_shell();
    window.set_layer(Layer::Bottom);
    window.set_namespace(Some("babydra-dismiss"));
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
        window.set_margin(edge, 0);
    }
    window.set_exclusive_zone(0);
    window.set_keyboard_mode(KeyboardMode::None);

    let gesture = gtk4::GestureClick::new();
    let catcher = window.clone();
    gesture.connect_pressed(move |_, _, _, _| {
        catcher.set_visible(false);
        ui_kit::overlay::context_menu::dismiss_all();
        island::ui::popover::dismiss_all_popovers();
    });
    window.add_controller(gesture);
    window.set_visible(false);
    window
}
