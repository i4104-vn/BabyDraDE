use std::time::Duration;

use animation_gtk::slide_in;
use gtk4::prelude::*;
use gtk4_layer_shell::{KeyboardMode, LayerShell};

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

/// Wires popover map/unmap handling: slide-in animation, capsule CSS state and, for modal
/// popovers, keyboard mode and deferred focus.
pub(super) fn configure(
    popover: &gtk4::Popover,
    capsule: &gtk4::Box,
    content: &gtk4::Box,
    ms: u64,
    modal: bool,
) {
    let content_map = content.clone();
    let capsule_map = capsule.clone();
    let focus_popover = modal.then(|| popover.clone());
    popover.connect_map(move |_| {
        capsule_map.add_css_class("popover-open");
        if let Some(focus_popover) = &focus_popover {
            set_layer_keyboard_mode(focus_popover, KeyboardMode::OnDemand);
            let focus_box = content_map.clone();
            let focus_popover_c = focus_popover.clone();
            gtk4::glib::timeout_add_local_once(Duration::from_millis(40), move || {
                if !focus_popover_c.is_visible() {
                    return;
                }
                focus_popover_c.grab_focus();
                focus_box.grab_focus();
            });
        }
        slide_in(
            content_map.upcast_ref(),
            animation_gtk::SlideDirection::Down,
            15,
            ms,
        );
    });

    let capsule_unmap = capsule.clone();
    popover.connect_unmap(move |popover| {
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
