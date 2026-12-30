use super::{controller, ui};
use crate::adapters::inbound::topbar::island::{
    IslandCtx, IslandFeature, NotchWidget, CAPSULE_HEIGHT, CAPSULE_WIDTH,
};
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use common::constants::island::CLIPBOARD_PRIORITY;
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;
use ui::{render_popover, ClipboardPopover};

use common::constants::island::{
    CLIPBOARD_CLOSE_GRACE, CLIPBOARD_ENABLED_CHECK_INTERVAL, CLIPBOARD_POPUP_DURATION,
};

pub struct ClipboardFeature {
    widgets: NotchWidget,
    popover: Rc<RefCell<Option<ClipboardPopover>>>,
    selected: Rc<Cell<usize>>,
    last_revision: u64,
    enabled: bool,
    enabled_checked_at: Instant,
    suppress_close_grace: Rc<Cell<bool>>,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
}

impl ClipboardFeature {
    pub fn new(
        revision: u64,
        enabled: bool,
        reader: Arc<dyn TopbarReadPort>,
        commands: Arc<dyn TopbarCommandPort>,
    ) -> Self {
        Self {
            widgets: NotchWidget::new("paste", &trans("island.clipboard_notch")),
            popover: Rc::new(RefCell::new(None)),
            selected: Rc::new(Cell::new(0)),
            last_revision: revision,
            enabled,
            enabled_checked_at: Instant::now(),
            suppress_close_grace: Rc::new(Cell::new(false)),
            reader,
            commands,
        }
    }

    fn render_current_list(&mut self) {
        let entries = self.reader.clipboard_history();
        self.last_revision = self.reader.clipboard_revision();
        if entries.is_empty() {
            self.selected.set(0);
        } else if self.selected.get() >= entries.len() {
            self.selected.set(entries.len() - 1);
        }
        if let Some(popover) = self.popover.borrow().as_ref() {
            render_popover(
                popover,
                &entries,
                self.selected.get(),
                self.reader.clipboard_max_items(),
            );
        }
    }
}

impl IslandFeature for ClipboardFeature {
    fn id(&self) -> &'static str {
        "clipboard"
    }

    fn priority(&self) -> u32 {
        CLIPBOARD_PRIORITY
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
        let ctx = ctx.clone();
        let popover = ClipboardPopover::new(&ctx.capsule());
        let popover_rc = self.popover.clone();
        let selected = self.selected.clone();

        controller::pointer::wire(
            &popover,
            selected.clone(),
            popover_rc.clone(),
            &ctx,
            self.reader.clone(),
            self.commands.clone(),
        );

        let key_selected = selected.clone();
        let key_popover = popover_rc.clone();
        let ctx_for_keys = ctx.clone();
        let reader_for_keys = self.reader.clone();
        let commands_for_keys = self.commands.clone();
        ctx.attach_keyboard(&popover.popover, &popover.popover_box, move || {
            controller::create_keyboard_controller(
                key_selected.clone(),
                key_popover.clone(),
                ctx_for_keys.clone(),
                reader_for_keys.clone(),
                commands_for_keys.clone(),
            )
        });

        let trigger_popover = popover_rc.clone();
        let trigger_selected = selected.clone();
        let ctx_for_trigger = ctx.clone();
        let reader_for_trigger = self.reader.clone();
        ctx.on_trigger(move || {
            if !reader_for_trigger.clipboard_enabled() {
                return;
            }
            let Some(popover) = trigger_popover.borrow().as_ref().cloned() else {
                return;
            };
            if popover.is_visible() {
                popover.popdown();
                ctx_for_trigger.release_override();
                ctx_for_trigger.hide();
                ctx_for_trigger.tick();
                return;
            }
            trigger_selected.set(0);
            ctx_for_trigger.dismiss_popovers();
            ctx_for_trigger.override_show_for(CLIPBOARD_POPUP_DURATION);
            ctx_for_trigger.tick();
            let entries = reader_for_trigger.clipboard_history();
            if popover.root().is_some() {
                let max = reader_for_trigger.clipboard_max_items();
                render_popover(&popover, &entries, 0, max);
                popover.popup_when_ready();
            }
        });

        let close_grace = self.suppress_close_grace.clone();
        let ctx_for_closed = ctx.clone();
        popover.popover.connect_closed(move |_| {
            if close_grace.replace(false) {
                return;
            }
            ctx_for_closed.show_for(CLIPBOARD_CLOSE_GRACE);
        });
        let close_grace = self.suppress_close_grace.clone();
        popover
            .popover
            .connect_show(move |_| close_grace.set(false));

        self.popover.replace(Some(popover));
        self.widgets.container.clone().upcast()
    }

    fn tick(&mut self, _ctx: &IslandCtx) {
        if self.enabled_checked_at.elapsed() >= CLIPBOARD_ENABLED_CHECK_INTERVAL {
            self.enabled = self.reader.clipboard_enabled();
            self.enabled_checked_at = Instant::now();
        }
        if self.enabled && self.reader.clipboard_revision() != self.last_revision {
            self.render_current_list();
        }
    }

    fn on_click(&mut self) {
        let Some(popover) = self.popover.borrow().as_ref().cloned() else {
            return;
        };
        if !popover.is_visible() {
            self.selected.set(0);
            let entries = self.reader.clipboard_history();
            render_popover(&popover, &entries, 0, self.reader.clipboard_max_items());
        }
        popover.toggle();
    }

    fn on_hide(&mut self) {
        if let Some(popover) = self.popover.borrow().as_ref().filter(|p| p.is_visible()) {
            self.suppress_close_grace.set(true);
            popover.popdown();
        }
    }
}
