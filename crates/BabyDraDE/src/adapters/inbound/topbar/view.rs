use super::shell_gate::{install_dismiss_layer, StatusGate, TopbarHealth};
use super::skeleton::{
    build_center_skeleton, build_left_skeleton, build_right_skeleton, make_slot_stack,
};
use super::{control, island, system};
use crate::adapters::inbound::preload;
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{DesktopPort, RecordingPort, TopbarCommandPort, TopbarReadPort};
use crate::application::queries::{LeftPillQueryHandler, TopbarQueryHandler};
use common::constants::topbar::{
    PANEL_MARGIN_X, PANEL_MARGIN_Y, TOPBAR_EXCLUSIVE_ZONE, TOPBAR_NAMESPACE,
};
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CenterBox};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use island::IslandCapsule;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use system::LeftPill;
use ui_kit::overlay::context_menu;

fn build_panel_window(app: &Application) -> ApplicationWindow {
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
    window
}

struct StartupStacks {
    left_stack: gtk4::Stack,
    center_stack: gtk4::Stack,
    gate: StatusGate,
}

fn spawn_startup_loads(
    left_query: Arc<LeftPillQueryHandler>,
    topbar_query: Arc<TopbarQueryHandler>,
    power_action: Arc<ExecutePowerActionHandler>,
    stacks: StartupStacks,
) {
    let reader_for_left = stacks.gate.reader.clone();
    let commands_for_left = stacks.gate.commands.clone();
    let apply_left_stack = stacks.left_stack;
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

    let apply_island = stacks.gate.island.clone();
    let apply_center_stack = stacks.center_stack;
    let topbar_query_for_island = topbar_query.clone();
    let island_gate = stacks.gate.clone();
    preload::spawn_preload(
        "babydra-topbar-island-startup",
        move || topbar_query_for_island.execute_island(),
        move |loaded| {
            let loaded = Rc::new(loaded);
            let island = IslandCapsule::new(
                &loaded,
                power_action,
                island_gate.reader.clone(),
                island_gate.commands.clone(),
                island_gate.desktop.clone(),
                island_gate.recording.clone(),
            );
            apply_center_stack.add_named(island.widget(), Some("content"));
            apply_center_stack.set_visible_child_name("content");
            *apply_island.borrow_mut() = Some(island);
        },
    );

    let apply_system = stacks.gate.clone();
    let topbar_query_for_system = topbar_query.clone();
    preload::spawn_preload(
        "babydra-topbar-system-startup",
        move || topbar_query_for_system.execute_system(),
        move |loaded| {
            *apply_system.preload.borrow_mut() = Some(Rc::new(loaded));
            apply_system.schedule();
        },
    );

    let apply_tray = stacks.gate;
    preload::spawn_preload(
        "babydra-topbar-tray-startup",
        move || topbar_query.execute_tray(),
        move |loaded| {
            *apply_tray.tray_preload.borrow_mut() = Some(Rc::new(loaded));
            apply_tray.schedule();
        },
    );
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
    let window = build_panel_window(app);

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
        island_anchor: center_stack.clone(),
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

    let map_gate = gate.clone();
    window.connect_map(move |_| {
        if !map_gate.health.mark_healthy() {
            return;
        }
        map_gate.schedule();
    });

    window.present();

    spawn_startup_loads(
        left_query,
        topbar_query,
        power_action,
        StartupStacks {
            left_stack,
            center_stack,
            gate,
        },
    );

    install_dismiss_layer(app);
}
