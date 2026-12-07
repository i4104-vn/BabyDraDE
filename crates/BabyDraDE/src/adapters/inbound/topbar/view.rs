use super::{control, island, overlay, system};
use crate::adapters::inbound::preload as preload_worker;
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{DesktopPort, RecordingPort, TopbarCommandPort, TopbarReadPort};
use crate::application::queries::{LeftPillQueryHandler, TopbarPreload, TopbarQueryHandler};
use common::constants::topbar::{
    DISMISS_NAMESPACE, ICON_REVEAL_ANIMATION_MS, ICON_REVEAL_BASE_DELAY_MS, ICON_REVEAL_CLASS,
    ICON_REVEAL_STAGGER_MS, PANEL_MARGIN_X, PANEL_MARGIN_Y, TOPBAR_EXCLUSIVE_ZONE,
    TOPBAR_NAMESPACE,
};
use control::{attach_tray, create_status_section};
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CenterBox};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use island::DynamicIsland;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use system::LeftPill;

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

#[derive(Clone)]
struct StatusGate {
    window: ApplicationWindow,
    right_stack: gtk4::Stack,
    clock: gtk4::Button,
    health: TopbarHealth,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
    desktop: Arc<dyn DesktopPort>,
    recording: Arc<dyn RecordingPort>,
    preload: Rc<RefCell<Option<Rc<TopbarPreload>>>>,
    island: Rc<RefCell<Option<DynamicIsland>>>,
    started: Rc<Cell<bool>>,
}

impl StatusGate {
    fn schedule(&self) {
        if self.started.get() || !self.health.is_healthy() || self.preload.borrow().is_none() {
            return;
        }
        self.started.set(true);
        self.create_status();
    }

    fn create_status(&self) {
        if !self.health.is_healthy() {
            return;
        }
        let Some(preload) = self.preload.borrow().clone() else {
            return;
        };

        let island_open: Rc<dyn Fn() -> bool> = {
            let island = self.island.clone();
            Rc::new(move || island.borrow().as_ref().is_some_and(DynamicIsland::is_open))
        };

        let right_section = create_status_section(
            &self.window,
            &preload,
            &self.clock,
            self.reader.clone(),
            self.commands.clone(),
        );

        let island = self
            .island
            .borrow()
            .as_ref()
            .map(|island| island.widget().clone().upcast::<gtk4::Widget>());
        if let Some(island) = island {
            attach_tray(
                &right_section,
                &self.window,
                island,
                island_open,
                &self.health,
                &preload,
                self.reader.clone(),
                self.commands.clone(),
            );
        }

        reveal_icons_left_to_right(right_section.upcast_ref());
        self.right_stack.add_named(&right_section, Some("content"));
        self.right_stack.set_visible_child_name("content");
    }
}

pub(crate) fn attach(
    app: &Application,
    left_query: Arc<LeftPillQueryHandler>,
    topbar_query: Arc<TopbarQueryHandler>,
    topbar_reader: Arc<dyn TopbarReadPort>,
    power_action: Arc<ExecutePowerActionHandler>,
    topbar_commands: Arc<dyn TopbarCommandPort>,
    desktop: Arc<dyn DesktopPort>,
    recording: Arc<dyn RecordingPort>,
) {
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
    window.set_namespace(Some(TOPBAR_NAMESPACE));
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_margin(Edge::Top, PANEL_MARGIN_Y);
    window.set_margin(Edge::Left, PANEL_MARGIN_X);
    window.set_margin(Edge::Right, PANEL_MARGIN_X);
    window.set_exclusive_zone(TOPBAR_EXCLUSIVE_ZONE);
    window.set_keyboard_mode(KeyboardMode::None);

    let center_box = CenterBox::builder()
        .css_classes(["panel-box"])
        .hexpand(true)
        .build();

    let left_stack = make_slot_stack(&build_left_skeleton());
    center_box.set_start_widget(Some(&left_stack));

    let center_stack = make_slot_stack(&build_center_skeleton());
    center_box.set_center_widget(Some(&center_stack));

    let clock = control::clock::create_clock_widget(app, Rc::new(RefCell::new(None)));
    let right_stack = make_slot_stack(&build_right_skeleton(&clock));
    center_box.set_end_widget(Some(&right_stack));

    window.set_child(Some(&center_box));

    let gate = StatusGate {
        window: window.clone(),
        right_stack,
        clock,
        health: TopbarHealth::default(),
        reader: topbar_reader,
        commands: topbar_commands,
        desktop,
        recording,
        preload: Rc::new(RefCell::new(None)),
        island: Rc::new(RefCell::new(None)),
        started: Rc::new(Cell::new(false)),
    };
    let reader_for_left = gate.reader.clone();
    let commands_for_left = gate.commands.clone();

    let map_gate = gate.clone();
    window.connect_map(move |_| {
        if !map_gate.health.mark_healthy() {
            return;
        }
        map_gate.schedule();
    });

    window.present();

    let apply_left_stack = left_stack;
    let left_query = left_query.clone();
    let power_for_left = power_action.clone();
    preload_worker::spawn_preload(
        "babydra-topbar-left-startup",
        move || left_query.execute(),
        move |loaded| {
            let left_pill = LeftPill::new(
                &loaded,
                reader_for_left.clone(),
                power_for_left,
                commands_for_left,
            );
            apply_left_stack.add_named(left_pill.widget(), Some("content"));
            apply_left_stack.set_visible_child_name("content");
        },
    );

    let apply_gate = gate;
    let apply_center_stack = center_stack;
    let topbar_query = topbar_query.clone();
    let power_action_for_island = power_action.clone();
    preload_worker::spawn_preload(
        "babydra-topbar-startup",
        move || topbar_query.execute(),
        move |loaded| {
            let loaded = Rc::new(loaded);
            *apply_gate.preload.borrow_mut() = Some(loaded.clone());

            let island = DynamicIsland::new(
                &loaded,
                power_action_for_island,
                apply_gate.reader.clone(),
                apply_gate.commands.clone(),
                apply_gate.desktop.clone(),
                apply_gate.recording.clone(),
            );
            apply_center_stack.add_named(island.widget(), Some("content"));
            apply_center_stack.set_visible_child_name("content");
            *apply_gate.island.borrow_mut() = Some(island);

            apply_gate.schedule();
        },
    );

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

fn build_center_skeleton() -> gtk4::Box {
    let cluster = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    cluster.set_valign(gtk4::Align::Center);
    cluster.set_halign(gtk4::Align::Center);
    cluster.set_size_request(180, 28);

    let pill = build_skeleton_pill(180);
    pill.set_halign(gtk4::Align::Center);
    cluster.append(&pill);
    cluster
}

fn build_right_skeleton(clock: &gtk4::Button) -> gtk4::Box {
    let cluster = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    cluster.set_valign(gtk4::Align::Center);
    cluster.set_halign(gtk4::Align::End);
    cluster.set_size_request(228, 28);

    let tray = build_skeleton_pill(64);
    tray.add_css_class("panel-tray-box");

    let status = build_skeleton_pill(152);
    status.add_css_class("status-indicators-box");

    let spinner = gtk4::Spinner::new();
    spinner.add_css_class("status-icon");
    spinner.set_size_request(16, 16);
    spinner.set_hexpand(true);
    spinner.set_halign(gtk4::Align::Center);
    spinner.set_valign(gtk4::Align::Center);
    spinner.start();
    status.append(&spinner);
    status.append(clock);

    cluster.append(&tray);
    cluster.append(&status);
    cluster
}

fn is_reveal_icon(widget: &gtk4::Widget) -> bool {
    widget
        .css_classes()
        .iter()
        .any(|class| matches!(class.as_str(), "status-icon" | "panel-tray-item-btn"))
}

fn collect_reveal_icons(widget: &gtk4::Widget, icons: &mut Vec<gtk4::Widget>) {
    if is_reveal_icon(widget) {
        if widget.is_visible() {
            icons.push(widget.clone());
        }
        return;
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        collect_reveal_icons(&current, icons);
        child = current.next_sibling();
    }
}

pub(crate) fn trigger_icon_pop(icon: &gtk4::Widget) {
    icon.remove_css_class(ICON_REVEAL_CLASS);
    icon.set_opacity(1.0);
    icon.add_css_class(ICON_REVEAL_CLASS);
    let cleanup_icon = icon.clone();
    gtk4::glib::timeout_add_local_once(
        Duration::from_millis(ICON_REVEAL_ANIMATION_MS + 20),
        move || cleanup_icon.remove_css_class(ICON_REVEAL_CLASS),
    );
}

fn reveal_icons_left_to_right(container: &gtk4::Widget) {
    let mut icons = Vec::new();
    collect_reveal_icons(container, &mut icons);
    for (index, icon) in icons.into_iter().enumerate() {
        icon.set_opacity(0.0);
        let delay = Duration::from_millis(
            ICON_REVEAL_BASE_DELAY_MS + index as u64 * ICON_REVEAL_STAGGER_MS,
        );
        gtk4::glib::timeout_add_local_once(delay, move || trigger_icon_pop(&icon));
    }
}

fn make_slot_stack(skeleton: &impl IsA<gtk4::Widget>) -> gtk4::Stack {
    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    stack.set_transition_duration(80);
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
    window.set_namespace(Some(DISMISS_NAMESPACE));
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
