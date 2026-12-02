use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use services::config::{load_autostart_config, save_autostart_config};

use super::card::build_startup_card;

pub(super) fn reload_startup(
    flow: &gtk4::FlowBox,
    editor_box: &gtk4::Box,
    cmd_entry: &gtk4::Entry,
    editing_index: &Rc<RefCell<Option<usize>>>,
) {
    while let Some(child) = flow.first_child() {
        flow.remove(&child);
    }

    let config = load_autostart_config();
    for (idx, cmd) in config.commands.iter().enumerate() {
        let flow_e = flow.clone();
        let editor_e = editor_box.clone();
        let entry_e = cmd_entry.clone();
        let edit_idx_e = Rc::clone(editing_index);

        let flow_d = flow.clone();
        let editor_d = editor_box.clone();
        let entry_d = cmd_entry.clone();
        let edit_idx_d = Rc::clone(editing_index);

        let card = build_startup_card(
            idx,
            cmd,
            move |i, current_cmd| {
                *edit_idx_e.borrow_mut() = Some(i);
                entry_e.set_text(&current_cmd);
                editor_e.set_visible(true);
                entry_e.grab_focus();
                let _ = &flow_e;
            },
            move |i| {
                let mut cfg = load_autostart_config();
                if i < cfg.commands.len() {
                    cfg.commands.remove(i);
                    save_autostart_config(&cfg);
                }
                reload_startup(&flow_d, &editor_d, &entry_d, &edit_idx_d);
            },
        );
        flow.insert(&card, -1);
    }
}
