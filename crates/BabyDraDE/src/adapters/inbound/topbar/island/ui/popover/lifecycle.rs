use animation::gtk::{play, AnimationGeneration, GpuLayerBox, PlayOptions};
use animation::GpuFrame;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4_layer_shell::{KeyboardMode, LayerShell};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

fn set_layer_keyboard_mode(widget: &impl IsA<gtk4::Widget>, mode: KeyboardMode) {
    if let Some(root) = widget.root() {
        if let Some(window) = root.downcast_ref::<gtk4::Window>() {
            if window.is_layer_window() {
                window.set_keyboard_mode(mode);
            }
        }
    }
}

fn other_popover_open(capsule: &gtk4::Box, current: &gtk4::Popover) -> bool {
    let mut next = capsule.first_child();
    while let Some(child) = next {
        next = child.next_sibling();
        if let Some(popover) = child.downcast_ref::<gtk4::Popover>() {
            if popover.is_visible()
                && popover.upcast_ref::<gtk4::Widget>() != current.upcast_ref::<gtk4::Widget>()
            {
                return true;
            }
        }
    }
    false
}

pub(super) fn configure(
    popover: &gtk4::Popover,
    capsule: &gtk4::Box,
    content: &gtk4::Box,
    motion_layer: &GpuLayerBox,
    is_animating: &Rc<Cell<bool>>,
    generation: &AnimationGeneration,
    ms: u64,
    modal: bool,
) {
    let content_map = content.clone();
    let layer_map = motion_layer.clone();
    let capsule_map = capsule.clone();
    let popover_map = popover.clone();
    let focus_popover = modal.then(|| popover.clone());
    let is_animating_map = is_animating.clone();
    let generation_map = generation.clone();
    popover.connect_map(move |_| {
        ui_kit::overlay::cancel_exiting_popovers(Some(&popover_map));
        is_animating_map.set(false);
        let guard = generation_map.begin();
        capsule_map.add_css_class("popover-open");
        if let Some(focus_popover) = &focus_popover {
            set_layer_keyboard_mode(focus_popover, KeyboardMode::OnDemand);
            let focus_box = content_map.clone();
            let focus_popover_c = focus_popover.clone();
            glib::timeout_add_local_once(Duration::from_millis(40), move || {
                if !focus_popover_c.is_visible() {
                    return;
                }
                focus_popover_c.grab_focus();
                focus_box.grab_focus();
            });
        }
        let mut frame = GpuFrame::default();
        frame.opacity = 0.0;
        layer_map.set_frame(frame);
        content_map.set_visible(true);
        let cancelled = layer_map.clone();
        play(
            &layer_map,
            crate::domain::motion::popover_enter(Duration::from_millis(ms)),
            PlayOptions::new()
                .cancel(guard)
                .on_cancel(move || cancelled.reset_frame()),
        );
    });

    let capsule_unmap = capsule.clone();
    let layer_unmap = motion_layer.clone();
    let is_animating_unmap = is_animating.clone();
    let generation_unmap = generation.clone();
    popover.connect_unmap(move |popover| {
        is_animating_unmap.set(false);
        generation_unmap.advance();
        layer_unmap.reset_frame();
        let other_open = other_popover_open(&capsule_unmap, popover);
        if !other_open {
            capsule_unmap.remove_css_class("popover-open");
        }
        if modal {
            let mode = if other_open {
                KeyboardMode::OnDemand
            } else {
                KeyboardMode::None
            };
            set_layer_keyboard_mode(&capsule_unmap, mode);
        }
    });
}
