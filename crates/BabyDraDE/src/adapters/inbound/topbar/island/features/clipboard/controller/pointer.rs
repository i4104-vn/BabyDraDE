use crate::adapters::inbound::topbar::island::features::clipboard::ui::{
    render_popover, ClipboardPopover,
};
use crate::adapters::inbound::topbar::island::IslandCtx;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use common::constants::island::CLIPBOARD_MAX_VISIBLE_ITEMS;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

pub(crate) fn wire(
    popover: &ClipboardPopover,
    selected: Rc<Cell<usize>>,
    popover_rc: Rc<RefCell<Option<ClipboardPopover>>>,
    ctx: &IslandCtx,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) {
    for (row_index, row) in popover.rows.iter().enumerate() {
        let selected = selected.clone();
        let popover_widget = popover.popover.clone();
        let row_ctx = ctx.clone();
        let row_reader = reader.clone();
        let row_commands = commands.clone();
        row.click_gesture.connect_pressed(move |_, _, _, _| {
            let entries = row_reader.clipboard_history();
            if entries.is_empty() {
                return;
            }
            let start = if entries.len() <= CLIPBOARD_MAX_VISIBLE_ITEMS {
                0
            } else if selected.get() >= 3 {
                (selected.get() - 2).min(entries.len() - CLIPBOARD_MAX_VISIBLE_ITEMS)
            } else {
                0
            };
            if let Some(entry) = entries.get(start + row_index) {
                row_commands.copy_clipboard(entry);
            }
            popover_widget.popdown();
            row_ctx.release_override();
            row_ctx.hide();
            row_ctx.tick();
        });
    }

    for target in [
        popover.popover.clone().upcast::<gtk4::Widget>(),
        popover.popover_box.clone().upcast::<gtk4::Widget>(),
    ] {
        let selected = selected.clone();
        let popover_rc = popover_rc.clone();
        let scroll_reader = reader.clone();
        let scroll = gtk4::EventControllerScroll::new(
            gtk4::EventControllerScrollFlags::VERTICAL | gtk4::EventControllerScrollFlags::DISCRETE,
        );
        scroll.connect_scroll(move |_, _, dy| {
            let entries = scroll_reader.clipboard_history();
            if !entries.is_empty() {
                let current = selected.get();
                let next = if dy > 0.0 {
                    (current + 1) % entries.len()
                } else if dy < 0.0 {
                    if current == 0 {
                        entries.len() - 1
                    } else {
                        current - 1
                    }
                } else {
                    current
                };
                selected.set(next);
                if let Some(popover) = popover_rc.borrow().as_ref() {
                    render_popover(popover, &entries, next, scroll_reader.clipboard_max_items());
                }
            }
            gtk4::glib::Propagation::Stop
        });
        target.add_controller(scroll);
    }
}
