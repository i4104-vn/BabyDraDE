use super::super::widgets::{menu, render};
use super::TrayController;
use crate::adapters::inbound::topbar::trigger_icon_pop;
use crate::domain::topbar::TrayItem;
use common::constants::topbar::{
    TRAY_CELL_SPACING, TRAY_COMPACT_ICON_COUNT, TRAY_FALLBACK_CELL_WIDTH,
};
use common::enums::{TrayIconSync, TraySyncMode};
use gtk4::prelude::*;
use render::{build_tray_button, compact_row_width, full_row_width, update_tray_button};
use std::collections::HashMap;

fn natural_width<W: IsA<gtk4::Widget>>(widget: &W) -> i32 {
    widget.measure(gtk4::Orientation::Horizontal, -1).1
}

fn positive_or(measured: i32, fallback: i32) -> i32 {
    if measured > 0 {
        measured
    } else {
        fallback
    }
}

fn item_key(item: &TrayItem) -> (&str, &str) {
    (&item.service, &item.path)
}

fn build_position_map(items: &[TrayItem]) -> HashMap<(&str, &str), usize> {
    items
        .iter()
        .enumerate()
        .map(|(index, item)| (item_key(item), index))
        .collect()
}

struct ReconciledButtons {
    buttons: Vec<gtk4::Button>,
    widths: Vec<i32>,
    new_buttons: Vec<gtk4::Button>,
}

impl TrayController {
    fn reconcile_buttons(
        &self,
        old_items: &[TrayItem],
        items: &[TrayItem],
        buttons: &[gtk4::Button],
        widths: &[i32],
        old_positions: &HashMap<(&str, &str), usize>,
        mode: TraySyncMode,
    ) -> ReconciledButtons {
        let mut next_buttons = Vec::with_capacity(items.len());
        let mut next_widths = Vec::with_capacity(items.len());
        let mut new_buttons = Vec::new();

        for item in items {
            let key = item_key(item);
            if let Some(&index) = old_positions.get(&key) {
                let old = &old_items[index];
                let btn = buttons[index].clone();
                let icon_changed = old.icon_name != item.icon_name;
                if icon_changed || old.title != item.title {
                    let icon_sync = if icon_changed {
                        TrayIconSync::Changed
                    } else {
                        TrayIconSync::Unchanged
                    };
                    update_tray_button(&btn, item, icon_sync);
                }
                let width = if icon_changed {
                    positive_or(natural_width(&btn), self.icon_width.get().max(1))
                } else {
                    widths[index]
                };
                next_buttons.push(btn.clone());
                next_widths.push(width);
                if mode == TraySyncMode::Live {
                    new_buttons.push(btn);
                }
            } else {
                let btn = build_tray_button(item);
                menu::attach_tray_click_gesture(
                    &btn,
                    item,
                    &self.window,
                    self.reader.clone(),
                    self.commands.clone(),
                );
                self.widget.prepend(&btn);
                next_buttons.push(btn.clone());
                next_widths.push(positive_or(natural_width(&btn), TRAY_FALLBACK_CELL_WIDTH));
                if mode == TraySyncMode::Live {
                    new_buttons.push(btn);
                }
            }
        }

        ReconciledButtons {
            buttons: next_buttons,
            widths: next_widths,
            new_buttons,
        }
    }

    fn update_layout_metrics(&self, item_count: usize, widths: &mut [i32]) -> bool {
        let icon_width = widths
            .iter()
            .copied()
            .find(|width| *width > 0)
            .unwrap_or(TRAY_FALLBACK_CELL_WIDTH);
        for width in widths.iter_mut() {
            if *width <= 0 {
                *width = icon_width;
            }
        }
        let temperature_width =
            positive_or(natural_width(&self.temperature), TRAY_FALLBACK_CELL_WIDTH);
        let ime_width = positive_or(natural_width(&self.ime), TRAY_FALLBACK_CELL_WIDTH);
        let fixed_width = temperature_width + TRAY_CELL_SPACING + ime_width;
        let was_compact = self.target_width.get() <= self.compact_width.get();
        let compact = compact_row_width(item_count, icon_width, fixed_width);
        let full = full_row_width(item_count, icon_width, fixed_width);
        self.icon_width.set(icon_width);
        self.temperature_width.set(temperature_width);
        self.ime_width.set(ime_width);
        self.compact_width.set(compact);
        self.full_width.set(full);
        self.item_count.set(item_count);
        was_compact
    }

    pub(super) fn sync_items(&self, items: &[TrayItem], mode: TraySyncMode) {
        let old_items = self.snapshot.borrow();
        let mut buttons = self.buttons.borrow_mut();
        let mut widths = self.icon_widths.borrow_mut();

        let old_positions = build_position_map(&old_items);
        let new_keys = build_position_map(items);
        let mut reconciled =
            self.reconcile_buttons(&old_items, items, &buttons, &widths, &old_positions, mode);

        for (index, item) in old_items.iter().enumerate() {
            if !new_keys.contains_key(&item_key(item)) {
                self.widget.remove(&buttons[index]);
            }
        }

        let old_survivors: Vec<_> = old_items
            .iter()
            .map(item_key)
            .filter(|key| new_keys.contains_key(key))
            .collect();
        let new_order: Vec<_> = items.iter().map(item_key).collect();
        if old_survivors != new_order {
            self.generation.set(self.generation.get().wrapping_add(1));
            for (index, btn) in reconciled.buttons.iter().enumerate() {
                let after = index.checked_sub(1).map(|prev| &reconciled.buttons[prev]);
                self.widget.reorder_child_after(btn, after);
            }
        }

        let was_compact = self.update_layout_metrics(items.len(), &mut reconciled.widths);
        drop(old_items);
        *self.snapshot.borrow_mut() = items.to_vec();
        *buttons = reconciled.buttons;
        *widths = reconciled.widths;
        drop(buttons);
        drop(widths);

        let visible = if was_compact {
            self.target_width.set(self.compact_width.get());
            items.len().min(TRAY_COMPACT_ICON_COUNT)
        } else {
            self.target_width.set(self.full_width.get());
            items.len()
        };
        self.visible_count.set(visible);
        self.apply_visible_count(visible);
        for btn in reconciled.new_buttons {
            if btn.is_visible() {
                btn.set_width_request(-1);
                trigger_icon_pop(btn.upcast_ref::<gtk4::Widget>());
            }
        }
    }
}
