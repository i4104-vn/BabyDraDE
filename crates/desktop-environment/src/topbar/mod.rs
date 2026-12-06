pub mod bridge;
pub mod control;
pub mod island;
mod overlay;
pub mod system;
use control::{attach_tray, create_status_section};
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CenterBox};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use island::DynamicIsland;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use system::LeftPill;

const POLL_START_DELAY: Duration = Duration::from_millis(500);
const TRAY_REVEAL_DELAY: Duration = Duration::from_millis(100);

thread_local! {
    static DISMISS_LAYER: RefCell<Option<ApplicationWindow>> = const { RefCell::new(None) };
}

#[derive(Clone, Debug, Default)]
pub(crate) struct TopbarHealth {
    is_healthy: Rc<Cell<bool>>,
}

impl TopbarHealth {
    pub(crate) fn is_healthy(&self) -> bool {
        self.is_healthy.get()
    }

    fn mark_healthy(&self) -> bool {
        !self.is_healthy.replace(true)
    }
}

pub(crate) const PANEL_MARGIN_X: i32 = 8;
pub(crate) const PANEL_MARGIN_Y: i32 = 8;

pub(crate) fn attach(app: &Application) {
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

    let right_stack = make_slot_stack(&build_right_skeleton());
    center_box.set_end_widget(Some(&right_stack));

    window.set_child(Some(&center_box));

    let health = TopbarHealth::default();
    let map_health = health.clone();
    let map_window = window.clone();
    let map_right_stack = right_stack.clone();
    let map_island = dynamic_island.widget().clone().upcast::<gtk4::Widget>();
    let map_island_check = dynamic_island.clone();
    window.connect_map(move |_| {
        if !map_health.mark_healthy() {
            return;
        }

        let window = map_window.clone();
        let right_stack = map_right_stack.clone();
        let island = map_island.clone();
        let island_check = map_island_check.clone();
        let health = map_health.clone();
        gtk4::glib::timeout_add_local_once(POLL_START_DELAY, move || {
            if !health.is_healthy() {
                return;
            }

            let island_open: Rc<dyn Fn() -> bool> = Rc::new(move || island_check.is_open());
            let right_section = create_status_section(&window);
            right_stack.add_named(&right_section, Some("content"));
            right_stack.set_visible_child_name("content");

            let tray_window = window.clone();
            let tray_island = island;
            let tray_health = health.clone();
            gtk4::glib::timeout_add_local_once(TRAY_REVEAL_DELAY, move || {
                if !tray_health.is_healthy() {
                    return;
                }
                attach_tray(
                    &right_section,
                    &tray_window,
                    tray_island,
                    island_open,
                    &tray_health,
                );
            });
        });
    });

    window.present();

    gtk4::glib::idle_add_local_once(move || {
        let left_pill = LeftPill::new();
        left_stack.add_named(left_pill.widget(), Some("content"));
        left_stack.set_visible_child_name("content");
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
    let cluster = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    cluster.set_valign(gtk4::Align::Center);
    cluster.set_halign(gtk4::Align::End);
    cluster.set_size_request(228, 28);

    let spinner = gtk4::Spinner::new();
    spinner.set_size_request(18, 18);
    spinner.set_hexpand(true);
    spinner.set_halign(gtk4::Align::Center);
    spinner.set_valign(gtk4::Align::Center);
    spinner.start();

    cluster.append(&spinner);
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

#[cfg(test)]
mod tests {
    use super::TopbarHealth;

    #[test]
    fn health_transitions_once() {
        let health = TopbarHealth::default();

        assert!(!health.is_healthy());
        assert!(health.mark_healthy());
        assert!(health.is_healthy());
        assert!(!health.mark_healthy());
        assert!(health.is_healthy());
    }
}
