use super::skeleton::{
    build_center_skeleton, build_left_skeleton, build_right_skeleton, make_slot_stack,
    reveal_icons_left_to_right,
};
use super::{control, island, overlay, system};
use crate::adapters::inbound::preload;
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{DesktopPort, RecordingPort, TopbarCommandPort, TopbarReadPort};
use crate::application::queries::{LeftPillQueryHandler, TopbarPreload, TopbarQueryHandler};
use common::constants::topbar::{
    DISMISS_NAMESPACE, PANEL_MARGIN_X, PANEL_MARGIN_Y, TOPBAR_EXCLUSIVE_ZONE, TOPBAR_NAMESPACE,
};
use control::{attach_tray, create_status_section};
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CenterBox};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use island::IslandCapsule;
use std::cell::{Cell, RefCell};
use std::io::Write;
use std::rc::Rc;
use std::sync::Arc;
use system::LeftPill;
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};
use ui_kit::overlay::context_menu;

const LOG_FILE: &str = ".babydra/logs.txt";

fn log(message: &str) {
    if let Some(home) = std::env::var("HOME").ok() {
        let path = std::path::Path::new(&home).join(LOG_FILE);
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&path)
            .unwrap_or_else(|_| {
                std::fs::File::create(&path).unwrap();
                std::fs::OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(&path)
                    .unwrap()
            });
        let _ = file.write_all(format!("{}\n", message).as_bytes());
    }
}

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
    island_anchor: gtk4::Widget,
    health: TopbarHealth,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
    desktop: Arc<dyn DesktopPort>,
    recording: Arc<dyn RecordingPort>,
    preload: Rc<RefCell<Option<Rc<TopbarPreload>>>>,
    tray_preload: Rc<RefCell<Option<Rc<TopbarPreload>>>>,
    right_section: Rc<RefCell<Option<gtk4::Box>>>,
    island: Rc<RefCell<Option<IslandCapsule>>>,
    started: Rc<Cell<bool>>,
    tray_started: Rc<Cell<bool>>,
}

impl StatusGate {
    fn schedule(&self) {
        if !self.health.is_healthy() {
            return;
        }
        if !self.health.is_healthy() {
            return;
        }
        if !self.started.get() {
            let Some(preload) = self.preload.borrow().clone() else {
                return;
            };
            self.started.set(true);
            let section = create_status_section(
                &self.window,
                &preload,
                &self.clock,
                self.reader.clone(),
                self.commands.clone(),
            );
            reveal_icons_left_to_right(section.upcast_ref());
            self.right_stack.add_named(&section, Some("content"));
            self.right_stack.set_visible_child_name("content");
            *self.right_section.borrow_mut() = Some(section);
        }
        if !self.tray_started.get() {
            let (Some(section), Some(preload)) = (
                self.right_section.borrow().clone(),
                self.tray_preload.borrow().clone(),
            ) else {
                return;
            };
            self.tray_started.set(true);
            attach_tray(
                &section,
                &self.window,
                self.island_anchor.clone(),
                {
                    let island = self.island.clone();
                    Rc::new(move || island.borrow().as_ref().is_some_and(IslandCapsule::is_open))
                },
                &self.health,
                &preload,
                self.reader.clone(),
                self.commands.clone(),
            );
        }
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
    log("topbar attach started");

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
        context_menu::dismiss_all();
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

    log("topbar window configured");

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
        island_anchor: center_stack.clone().upcast(),
        health: TopbarHealth::default(),
        reader: topbar_reader,
        commands: topbar_commands,
        desktop,
        recording,
        preload: Rc::new(RefCell::new(None)),
        tray_preload: Rc::new(RefCell::new(None)),
        right_section: Rc::new(RefCell::new(None)),
        island: Rc::new(RefCell::new(None)),
        started: Rc::new(Cell::new(false)),
        tray_started: Rc::new(Cell::new(false)),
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

    log("topbar window presented");

    let apply_left_stack = left_stack;
    let left_query = left_query.clone();
    log("topbar left preload spawned");
    let power_for_left = power_action.clone();
    preload::spawn_preload(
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
    log("topbar left preload completed");

    let apply_island = gate.island.clone();
    let apply_center_stack = center_stack.clone();
    let topbar_query_for_island = topbar_query.clone();
    let power_action_for_island = power_action.clone();
    let island_gate = gate.clone();
    preload::spawn_preload(
        "babydra-topbar-island-startup",
        move || topbar_query_for_island.execute_island(),
        move |loaded| {
            log("topbar island loading started");
            let loaded = Rc::new(loaded);

            let island = IslandCapsule::new(
                &loaded,
                power_action_for_island,
                island_gate.reader.clone(),
                island_gate.commands.clone(),
                island_gate.desktop.clone(),
                island_gate.recording.clone(),
            );
            log("topbar island capsule created");
            apply_center_stack.add_named(island.widget(), Some("content"));
            apply_center_stack.set_visible_child_name("content");
            *apply_island.borrow_mut() = Some(island);
            log("topbar island preload completed");
        },
    );
    log("topbar island preload completed");

    let apply_system = gate.clone();

    let topbar_query_for_system = topbar_query.clone();
    preload::spawn_preload(
        "babydra-topbar-system-startup",
        move || topbar_query_for_system.execute_system(),
        move |loaded| {
            *apply_system.preload.borrow_mut() = Some(Rc::new(loaded));
            apply_system.schedule();
        },
    );
    log("topbar system preload completed");

    let apply_tray = gate;
    preload::spawn_preload(
        "babydra-topbar-tray-startup",
        move || topbar_query.execute_tray(),
        move |loaded| {
            *apply_tray.tray_preload.borrow_mut() = Some(Rc::new(loaded));
            apply_tray.schedule();
        },
    );
    log("topbar tray preload completed");

    DISMISS_LAYER.with(|slot| *slot.borrow_mut() = Some(create_dismiss_layer(app)));
    context_menu::set_visibility_hook(|open| {
        DISMISS_LAYER.with(|slot| {
            if let Some(window) = slot.borrow().as_ref() {
                window.set_visible(open);
            }
        });
    });
    context_menu::set_before_open_hook(overlay::dismiss_panels_and_island_popovers);
    log("topbar attach completed");
}

fn create_dismiss_layer(app: &Application) -> ApplicationWindow {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("BabyDraDE Dismiss Layer")
        .decorated(false)
        .build();
    window.add_css_class("dismiss-layer");

    init_layer_window(
        &window,
        &LayerWindowConfig {
            layer: Layer::Bottom,
            keyboard_mode: KeyboardMode::None,
            exclusive_zone: 0,
            anchors: &[
                (Edge::Top, true),
                (Edge::Bottom, true),
                (Edge::Left, true),
                (Edge::Right, true),
            ],
            margin_bottom: 0,
            namespace: Some(DISMISS_NAMESPACE),
        },
    );

    let gesture = gtk4::GestureClick::new();
    let catcher = window.clone();
    gesture.connect_pressed(move |_, _, _, _| {
        catcher.set_visible(false);
        context_menu::dismiss_all();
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
