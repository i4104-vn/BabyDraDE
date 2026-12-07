use super::row::ClipboardItemRow;
use crate::adapters::inbound::topbar::island::ui::IslandPopover;
use gtk4::prelude::*;
use gtk4::{Align, Label, Orientation};
use services::i18n::trans;
use std::ops::Deref;
use ui_kit::icons::get_icon;

pub use common::constants::island::CLIPBOARD_MAX_VISIBLE_ITEMS as MAX_VISIBLE_ITEMS;

#[derive(Clone)]
pub struct ClipboardPopover {
    pub base: IslandPopover,
    pub counter_label: Label,
    pub empty_label: Label,
    pub list_box: gtk4::Box,
    pub rows: Vec<ClipboardItemRow>,
}

impl Deref for ClipboardPopover {
    type Target = IslandPopover;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl ClipboardPopover {
    pub fn new(capsule: &gtk4::Box) -> Self {
        let base = IslandPopover::new_modal(
            capsule,
            "clipboard-popover control-popover",
            "clipboard-popover-box",
            400,
        );

        let header = gtk4::Box::new(Orientation::Horizontal, 8);
        header.add_css_class("clipboard-popover-header");
        header.set_valign(Align::Center);

        let icon = get_icon("paste", 14);
        icon.set_valign(Align::Center);
        header.append(&icon);

        let title_lbl = Label::new(Some(&trans("island.clipboard")));
        title_lbl.add_css_class("clipboard-popover-title");
        title_lbl.set_valign(Align::Center);
        header.append(&title_lbl);

        let counter_label = Label::new(Some("0/20"));
        counter_label.add_css_class("clipboard-popover-counter");
        counter_label.set_halign(Align::End);
        counter_label.set_hexpand(true);
        counter_label.set_valign(Align::Center);
        header.append(&counter_label);

        base.popover_box.append(&header);

        let empty_label = Label::new(Some(&trans("island.clipboard_empty")));
        empty_label.add_css_class("clipboard-popover-empty");
        empty_label.set_halign(Align::Center);
        empty_label.set_valign(Align::Center);
        empty_label.set_margin_top(14);
        empty_label.set_margin_bottom(14);
        base.popover_box.append(&empty_label);

        let list_box = gtk4::Box::new(Orientation::Vertical, 4);
        list_box.add_css_class("clipboard-popover-list");
        list_box.set_halign(Align::Fill);
        list_box.set_hexpand(true);

        let mut rows = Vec::with_capacity(MAX_VISIBLE_ITEMS);
        for _ in 0..MAX_VISIBLE_ITEMS {
            let row = ClipboardItemRow::new();
            list_box.append(&row.container);
            rows.push(row);
        }

        base.popover_box.append(&list_box);

        let hint_lbl = Label::new(Some(&trans("island.clipboard_hint")));
        hint_lbl.add_css_class("clipboard-popover-hint");
        hint_lbl.set_halign(Align::Center);
        base.popover_box.append(&hint_lbl);

        Self {
            base,
            counter_label,
            empty_label,
            list_box,
            rows,
        }
    }
}
