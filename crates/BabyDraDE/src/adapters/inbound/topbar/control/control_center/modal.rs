use crate::adapters::inbound::topbar::overlay::dismiss_all;
use animation::gtk::{AnimationGeneration, GpuLayerBox};
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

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
