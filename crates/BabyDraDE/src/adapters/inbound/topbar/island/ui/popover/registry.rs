use super::animation::popdown_animated;
use ::animation::gtk::{AnimationGeneration, GpuLayerBox};
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone)]
struct TrackedPopover {
    popover: gtk4::Popover,
    layer: GpuLayerBox,
    is_animating: Rc<Cell<bool>>,
    generation: AnimationGeneration,
    duration_ms: u64,
}

thread_local! {
    static OPEN_POPOVERS: RefCell<Vec<TrackedPopover>> = const { RefCell::new(Vec::new()) };
    static ISLAND_CAPSULE: RefCell<Option<gtk4::Box>> = const { RefCell::new(None) };
}

pub(super) fn track(
    popover: &gtk4::Popover,
    capsule: &gtk4::Box,
    layer: &GpuLayerBox,
    is_animating: &Rc<Cell<bool>>,
    generation: &AnimationGeneration,
    duration_ms: u64,
) {
    OPEN_POPOVERS.with(|list| {
        list.borrow_mut().push(TrackedPopover {
            popover: popover.clone(),
            layer: layer.clone(),
            is_animating: is_animating.clone(),
            generation: generation.clone(),
            duration_ms,
        });
    });
    ISLAND_CAPSULE.with(|slot| *slot.borrow_mut() = Some(capsule.clone()));
}

pub(super) fn escape_controller(popover: &gtk4::Popover) -> gtk4::EventControllerKey {
    let escape = gtk4::EventControllerKey::new();
    let popover = popover.clone();
    escape.connect_key_pressed(move |_, key, _, _| {
        if key == gtk4::gdk::Key::Escape && popover.is_visible() {
            let tracked = OPEN_POPOVERS.with(|list| {
                list.borrow()
                    .iter()
                    .find(|entry| entry.popover == popover)
                    .cloned()
            });
            if let Some(entry) = tracked {
                popdown_animated(
                    &entry.popover,
                    &entry.layer,
                    &entry.is_animating,
                    &entry.generation,
                    entry.duration_ms,
                    || {},
                );
            } else {
                popover.popdown();
            }
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    escape
}

pub fn dismiss_all_popovers() {
    let popovers = OPEN_POPOVERS.with(|list| list.borrow().clone());
    for entry in popovers {
        if entry.popover.is_visible() {
            popdown_animated(
                &entry.popover,
                &entry.layer,
                &entry.is_animating,
                &entry.generation,
                entry.duration_ms,
                || {},
            );
        }
    }
}

pub fn cancel_exiting_island_popovers() {
    let popovers = OPEN_POPOVERS.with(|list| list.borrow().clone());
    for entry in popovers {
        if entry.is_animating.get() && entry.popover.is_visible() {
            entry.generation.advance();
            entry.is_animating.set(false);
            entry.layer.reset_frame();
            entry.popover.popdown();
        }
    }
}

pub fn dismiss_outside(window: &gtk4::Widget, x: f64, y: f64) {
    let inside = ISLAND_CAPSULE.with(|slot| {
        slot.borrow().as_ref().is_some_and(|capsule| {
            capsule
                .translate_coordinates(window, 0.0, 0.0)
                .map(|(cx, cy)| {
                    x >= cx
                        && x <= cx + f64::from(capsule.width())
                        && y >= cy
                        && y <= cy + f64::from(capsule.height())
                })
                .unwrap_or(false)
        })
    });
    if !inside {
        dismiss_all_popovers();
    }
}
