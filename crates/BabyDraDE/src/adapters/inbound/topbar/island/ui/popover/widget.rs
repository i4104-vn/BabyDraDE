use super::{animation, lifecycle, registry};
use crate::adapters::inbound::topbar::overlay::dismiss_all;
use ::animation::gtk::{AnimationGeneration, GpuLayerBox};
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use ui_kit::components::{create_popover_raw, wrap_with_spotlight};

pub struct PopoverStyle<'a> {
    pub css_class: &'a str,
    pub box_css_class: &'a str,
    pub duration_ms: u64,
    pub modal: bool,
}

#[derive(Clone)]
pub struct IslandPopover {
    pub popover: gtk4::Popover,
    pub popover_box: gtk4::Box,
    motion_layer: GpuLayerBox,
    pub is_animating: Rc<Cell<bool>>,
    animation_generation: AnimationGeneration,
    duration_ms: u64,
}

impl IslandPopover {
    pub fn new_slide(
        capsule: &gtk4::Box,
        css_class: &str,
        box_css_class: &str,
        duration_ms: u64,
    ) -> Self {
        Self::new(
            capsule,
            PopoverStyle {
                css_class,
                box_css_class,
                duration_ms,
                modal: false,
            },
        )
    }

    pub fn new_modal(
        capsule: &gtk4::Box,
        css_class: &str,
        box_css_class: &str,
        duration_ms: u64,
    ) -> Self {
        Self::new(
            capsule,
            PopoverStyle {
                css_class,
                box_css_class,
                duration_ms,
                modal: true,
            },
        )
    }

    fn new(capsule: &gtk4::Box, style: PopoverStyle<'_>) -> Self {
        let popover = create_popover_raw(capsule, gtk4::PositionType::Bottom, style.css_class);
        popover.set_has_arrow(false);
        popover.set_offset(0, 10);
        popover.set_autohide(true);
        popover.set_focusable(style.modal);
        if !style.modal {
            popover.set_can_focus(false);
        }

        let popover_box = Self::content_box(style.box_css_class, style.modal);
        let motion_layer = GpuLayerBox::new(&wrap_with_spotlight(&popover_box, 24.0));
        let is_animating = Rc::new(Cell::new(false));
        let animation_generation = AnimationGeneration::new();
        popover.set_child(Some(&motion_layer));
        popover.add_controller(registry::escape_controller(&popover));
        registry::track(
            &popover,
            capsule,
            &motion_layer,
            &is_animating,
            &animation_generation,
            style.duration_ms,
        );
        lifecycle::configure(
            &popover,
            capsule,
            &popover_box,
            &motion_layer,
            &is_animating,
            &animation_generation,
            style.duration_ms,
            style.modal,
        );

        Self {
            popover,
            popover_box,
            motion_layer,
            is_animating,
            animation_generation,
            duration_ms: style.duration_ms,
        }
    }

    fn content_box(css_class: &str, focusable: bool) -> gtk4::Box {
        let box_ = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        box_.add_css_class(css_class);
        box_.set_focusable(focusable);
        box_.set_can_focus(focusable);
        box_
    }

    pub fn is_visible(&self) -> bool {
        self.popover.is_visible() || self.popover.property::<bool>("visible")
    }

    pub fn root(&self) -> Option<gtk4::Root> {
        self.popover.root()
    }

    pub fn popup(&self) {
        if self.popover.parent().is_none() || self.popover.root().is_none() {
            return;
        }
        dismiss_all();
        self.cancel_animation();
        self.popover.popup();
    }

    pub fn popup_when_ready(&self) {
        if self
            .popover
            .parent()
            .is_some_and(|parent| parent.is_mapped() && parent.width() > 0)
        {
            self.popup();
            return;
        }

        let popover = self.clone();
        let mut attempts = 0_u8;
        gtk4::glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
            attempts += 1;
            let ready = popover
                .popover
                .parent()
                .is_some_and(|parent| parent.is_mapped() && parent.width() > 0);
            if ready {
                popover.popup();
                return gtk4::glib::ControlFlow::Break;
            }
            if attempts >= 25 {
                popover.popup();
                return gtk4::glib::ControlFlow::Break;
            }
            gtk4::glib::ControlFlow::Continue
        });
    }

    pub fn popdown(&self) {
        animation::popdown_animated(
            &self.popover,
            &self.motion_layer,
            &self.is_animating,
            &self.animation_generation,
            self.duration_ms,
            || {},
        );
    }

    pub fn toggle(&self) {
        if !self.is_visible() {
            dismiss_all();
        }
        animation::toggle(
            &self.popover,
            &self.motion_layer,
            &self.is_animating,
            &self.animation_generation,
            self.duration_ms,
        );
    }

    pub fn cancel_animation(&self) {
        self.animation_generation.advance();
        self.is_animating.set(false);
        self.motion_layer.reset_frame();
        self.popover_box.set_opacity(1.0);
        self.popover_box.set_margin_top(0);
        self.popover_box.set_margin_bottom(0);
    }
}
