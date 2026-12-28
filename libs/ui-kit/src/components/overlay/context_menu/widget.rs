use super::models::{dismiss_open_except, notify_before_open, notify_visibility, wire_row_hover};
use super::motion::popdown_popover_animated;
use super::*;
use crate::components::overlay::{
    fit_popover_at_point, CrossAlign, FitPolicy, ScreenRect, ANCHOR_GAP, EDGE_MARGIN,
};

impl ContextMenu {
    pub fn append<W: IsA<gtk4::Widget>>(&self, widget: &W) {
        self.vbox.append(widget);
    }
    pub fn widget(&self) -> &Popover {
        &self.popover
    }
    pub fn container(&self) -> &Box {
        &self.vbox
    }
    pub fn popup(&self) {
        dismiss_open_except(&self.popover);
        notify_before_open();
        if let Some((x, y)) = self.pointer_point {
            fit_popover_at_point(
                &self.popover,
                ScreenRect::new(x as i32, y as i32, 1, 1),
                gtk4::PositionType::Bottom,
                CrossAlign::Start,
                EDGE_MARGIN,
                ANCHOR_GAP,
                FitPolicy::Flip,
            );
        } else {
            self.popover.set_position(gtk4::PositionType::Bottom);
            self.popover.set_halign(gtk4::Align::Start);
            self.popover.set_offset(0, 8);
        }
        self.popover.popup();
        notify_visibility(true);
    }
    pub fn popdown(&self) {
        popdown_popover_animated(&self.popover);
    }
    pub fn build(self) -> (Popover, Box) {
        (self.popover, self.vbox)
    }
    pub(super) fn wire_click(&self, btn: &Button, on_click: impl Fn() + 'static) {
        let pop = self.popover.clone();
        let ancestors = self.ancestor_popovers.clone();
        let callback = Rc::new(on_click);
        btn.connect_clicked(move |_| {
            popdown_popover_animated(&pop);
            for ancestor in &ancestors {
                popdown_popover_animated(ancestor);
            }
            callback();
        });
    }
    pub(super) fn append_item(self, btn: Button, on_click: impl Fn() + 'static) -> Self {
        self.wire_click(&btn, on_click);
        let active_sub = self.active_subpopover.clone();
        let motion = gtk4::EventControllerMotion::new();
        motion.connect_enter(move |_, _, _| {
            if let Some(pop) = active_sub.borrow_mut().take() {
                popdown_popover_animated(&pop);
            }
        });
        btn.add_controller(motion);
        wire_row_hover(&btn);
        self.vbox.append(&btn);
        self
    }
    pub(super) fn ensure_footer_box(&mut self) -> Box {
        if let Some(fb) = &self.footer_box {
            return fb.clone();
        }

        let (footer_container, fb) = create_footer_box();
        self.vbox.append(&footer_container);
        self.footer_box = Some(fb.clone());
        fb
    }
}
