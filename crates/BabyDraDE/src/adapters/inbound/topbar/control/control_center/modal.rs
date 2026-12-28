use super::modules::{backlight, storage, volume};
use super::panel::build_control_center;
pub use super::panel::setup_click_outside_dismiss;
use super::sections::header::create_header_row;
use super::sections::toggle_grid::create_cc_grid;
use crate::adapters::inbound::topbar::overlay::dismiss_all;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use animation::gtk::{AnimationGeneration, GpuLayerBox};
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::components::wrap_with_spotlight;

pub type WindowSlot = Rc<RefCell<Option<gtk4::ApplicationWindow>>>;

#[derive(Clone)]
struct PanelEntry {
    window: gtk4::ApplicationWindow,
    motion_layer: GpuLayerBox,
    generation: AnimationGeneration,
    is_closing: Rc<Cell<bool>>,
    closing_done: Rc<Cell<bool>>,
}

thread_local! {
    static OPEN_PANELS: RefCell<Vec<PanelEntry>> = const { RefCell::new(Vec::new()) };
}

pub fn close_all_panels() {
    let windows = OPEN_PANELS.with(|panels| {
        panels
            .borrow()
            .iter()
            .map(|entry| entry.window.clone())
            .collect::<Vec<_>>()
    });
    for window in windows {
        window.close();
    }
}

pub fn cancel_exiting_panels(except: Option<&gtk4::ApplicationWindow>) {
    let exiting = OPEN_PANELS.with(|panels| {
        panels
            .borrow()
            .iter()
            .filter(|entry| {
                entry.is_closing.get() && except.is_none_or(|other| &entry.window != other)
            })
            .cloned()
            .collect::<Vec<_>>()
    });
    for entry in exiting {
        entry.generation.advance();
        entry.motion_layer.reset_frame();
        entry.closing_done.set(true);
        entry.window.close();
    }
}

pub fn attach_panel_lifecycle(
    window: &gtk4::ApplicationWindow,
    motion_layer: &GpuLayerBox,
    slot: WindowSlot,
) {
    dismiss_all();
    let generation = AnimationGeneration::new();
    let is_closing = Rc::new(Cell::new(false));
    let closing_done = Rc::new(Cell::new(false));
    OPEN_PANELS.with(|panels| {
        panels.borrow_mut().push(PanelEntry {
            window: window.clone(),
            motion_layer: motion_layer.clone(),
            generation: generation.clone(),
            is_closing: is_closing.clone(),
            closing_done: closing_done.clone(),
        });
    });

    {
        let generation = generation.clone();
        let motion_layer = motion_layer.clone();
        let window_map = window.clone();
        let is_closing = is_closing.clone();
        window.connect_map(move |_| {
            ui_kit::overlay::cancel_exiting_popovers(None);
            cancel_exiting_panels(Some(&window_map));
            is_closing.set(false);
            ui_kit::overlay::play_popover_enter(motion_layer.upcast_ref(), &generation);
        });
    }

    let window_close = window.clone();
    let motion_layer_close = motion_layer.clone();
    window.connect_close_request(move |_| {
        if !closing_done.get() {
            if !is_closing.get() {
                is_closing.set(true);
                let closing_done_c = closing_done.clone();
                let window_c = window_close.clone();
                ui_kit::overlay::play_popover_exit(
                    motion_layer_close.upcast_ref(),
                    &generation,
                    move || {
                        closing_done_c.set(true);
                        let window_idle = window_c.clone();
                        glib::idle_add_local_once(move || {
                            window_idle.close();
                        });
                    },
                );
            }
            return glib::Propagation::Stop;
        }
        unregister_panel(&window_close);
        if let Ok(mut borrow) = slot.try_borrow_mut() {
            *borrow = None;
        }
        glib::Propagation::Proceed
    });
}

fn unregister_panel(window: &gtk4::ApplicationWindow) {
    OPEN_PANELS.with(|panels| panels.borrow_mut().retain(|entry| &entry.window != window));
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

    let on_popover_toggled_opt = Some(on_popover_toggled.clone());
    rebuild_cc_contents(
        &main_box,
        on_popover_toggled_opt,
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
