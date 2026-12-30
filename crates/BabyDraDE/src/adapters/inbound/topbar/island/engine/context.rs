use super::handle::IslandViewHandle;
use super::IslandEngine;
use crate::adapters::inbound::topbar::island::services::ipc;
use crate::adapters::inbound::topbar::island::ui::popover::dismiss_all_popovers;
use common::constants::island::{CAPSULE_HEIGHT, CAPSULE_WIDTH};
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Weak;
use std::time::Duration;

#[derive(Clone)]
pub struct IslandCtx {
    capsule: gtk4::Box,
    handle: IslandViewHandle,
    engine: Weak<RefCell<IslandEngine>>,
    feature_id: &'static str,
}

impl IslandCtx {
    pub(crate) fn new(
        capsule: gtk4::Box,
        handle: IslandViewHandle,
        engine: Weak<RefCell<IslandEngine>>,
        feature_id: &'static str,
    ) -> Self {
        Self {
            capsule,
            handle,
            engine,
            feature_id,
        }
    }

    pub fn capsule(&self) -> gtk4::Box {
        self.capsule.clone()
    }

    pub fn show(&self) {
        self.handle.show();
    }

    pub fn show_for(&self, duration: Duration) {
        self.handle.show_for(duration);
    }

    pub fn hide(&self) {
        self.handle.hide();
    }

    pub fn override_show_for(&self, duration: Duration) {
        self.handle.override_show_for(duration);
    }

    pub fn release_override(&self) {
        self.handle.release_override();
    }

    pub fn tick(&self) {
        if let Some(engine) = self.engine.upgrade() {
            let rc = engine.clone();
            if let Ok(mut engine) = rc.try_borrow_mut() {
                engine.tick(&rc);
            };
        }
    }

    pub fn dismiss_popovers(&self) {
        dismiss_all_popovers();
    }

    pub fn attach_keyboard<F>(&self, popover: &gtk4::Popover, popover_box: &gtk4::Box, factory: F)
    where
        F: Fn() -> gtk4::EventControllerKey,
    {
        popover.add_controller(factory());
        popover_box.add_controller(factory());
        self.capsule.add_controller(factory());
        if let Some(root) = self.capsule.root() {
            if let Some(window) = root.downcast_ref::<gtk4::Window>() {
                window.add_controller(factory());
            }
        }
    }

    pub fn on_trigger<F: Fn() + 'static>(&self, callback: F) {
        ipc::register_trigger(self.feature_id, callback);
    }
}

pub trait IslandFeature {
    fn id(&self) -> &'static str;

    fn priority(&self) -> u32 {
        50
    }

    fn size(&self) -> (i32, i32) {
        (CAPSULE_WIDTH, CAPSULE_HEIGHT)
    }

    fn hover_keep(&self) -> bool {
        false
    }

    fn capsule_class(&self) -> Option<&'static str> {
        None
    }

    fn is_alive(&self) -> bool {
        false
    }

    fn is_popover_open(&self) -> bool {
        false
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget;

    fn tick(&mut self, _ctx: &IslandCtx) {}
    fn on_show(&mut self) {}
    fn on_hide(&mut self) {}
    fn on_click(&mut self) {}
}
