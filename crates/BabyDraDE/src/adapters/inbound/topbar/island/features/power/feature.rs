use super::{controller, ui};
use crate::adapters::inbound::topbar::island::{
    IslandCtx, IslandFeature, NotchWidget, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use crate::application::commands::power::ExecutePowerActionHandler;
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use ui::{execute_power_action, highlight_selection, PowerPopover};

use common::constants::island::{POWER_CLOSE_GRACE, POWER_POPUP_DURATION, POWER_PRIORITY};

pub struct PowerFeature {
    widgets: NotchWidget,
    popover: Rc<RefCell<Option<PowerPopover>>>,
    selected: Rc<Cell<usize>>,
    suppress_close_grace: Rc<Cell<bool>>,
    power_action: Arc<ExecutePowerActionHandler>,
}

impl PowerFeature {
    pub fn new(power_action: Arc<ExecutePowerActionHandler>) -> Self {
        Self {
            widgets: NotchWidget::new("power", &trans("island.power_notch")),
            popover: Rc::new(RefCell::new(None)),
            selected: Rc::new(Cell::new(0)),
            suppress_close_grace: Rc::new(Cell::new(false)),
            power_action,
        }
    }
}

impl IslandFeature for PowerFeature {
    fn id(&self) -> &'static str {
        "power"
    }

    fn priority(&self) -> u32 {
        POWER_PRIORITY
    }

    fn size(&self) -> (i32, i32) {
        (CAPSULE_WIDTH, CAPSULE_HEIGHT)
    }

    fn is_alive(&self) -> bool {
        self.is_popover_open()
    }

    fn is_popover_open(&self) -> bool {
        self.popover
            .borrow()
            .as_ref()
            .is_some_and(|p| p.is_visible())
    }

    fn build(&mut self, ctx: &IslandCtx) -> gtk4::Widget {
        let popover = PowerPopover::new(&ctx.capsule());
        let selected = self.selected.clone();
        let popover_rc = self.popover.clone();

        for (index, button) in popover.buttons.iter().enumerate() {
            let popover_clone = popover.clone();
            let ctx_clone = ctx.clone();
            let power_action = self.power_action.clone();
            button.click_gesture.connect_pressed(move |_, _, _, _| {
                execute_power_action(index, &popover_clone, power_action.clone());
                ctx_clone.release_override();
                ctx_clone.hide();
                ctx_clone.tick();
            });

            let popover_hover = popover.clone();
            let selected = selected.clone();
            button.motion_controller.connect_enter(move |_, _, _| {
                selected.set(index);
                highlight_selection(&popover_hover, index);
            });
        }

        let key_selected = selected.clone();
        let key_popover = popover_rc.clone();
        let power_action = self.power_action.clone();
        let ctx_for_keys = ctx.clone();
        ctx.attach_keyboard(&popover.popover, &popover.popover_box, move || {
            controller::create_keyboard_controller(
                key_selected.clone(),
                key_popover.clone(),
                ctx_for_keys.clone(),
                power_action.clone(),
            )
        });

        let popover_for_trigger = popover_rc.clone();
        let selected_for_trigger = selected.clone();
        let ctx_for_trigger = ctx.clone();
        ctx.on_trigger(move || {
            let Some(popover) = popover_for_trigger.borrow().as_ref().cloned() else {
                return;
            };
            if popover.is_visible() {
                popover.popdown();
                ctx_for_trigger.release_override();
                ctx_for_trigger.hide();
                ctx_for_trigger.tick();
                return;
            }
            selected_for_trigger.set(0);
            ctx_for_trigger.dismiss_popovers();
            ctx_for_trigger.override_show_for(POWER_POPUP_DURATION);
            ctx_for_trigger.tick();
            if popover.root().is_some() {
                highlight_selection(&popover, 0);
                popover.popup_when_ready();
            }
        });

        let close_grace = self.suppress_close_grace.clone();
        let ctx_for_closed = ctx.clone();
        popover.popover.connect_closed(move |_| {
            if close_grace.replace(false) {
                return;
            }
            ctx_for_closed.show_for(POWER_CLOSE_GRACE);
        });
        let close_grace = self.suppress_close_grace.clone();
        popover
            .popover
            .connect_show(move |_| close_grace.set(false));

        self.popover.replace(Some(popover));
        self.widgets.container.clone().upcast()
    }

    fn on_click(&mut self) {
        if let Some(popover) = self.popover.borrow().as_ref() {
            if !popover.is_visible() {
                self.selected.set(0);
                highlight_selection(popover, 0);
            }
            popover.toggle();
        }
    }

    fn on_hide(&mut self) {
        if let Some(popover) = self.popover.borrow().as_ref() {
            if popover.is_visible() {
                self.suppress_close_grace.set(true);
                popover.popdown();
            }
        }
    }
}
