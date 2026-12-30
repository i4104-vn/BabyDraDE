use super::super::widgets::{menu, render};
use super::TrayController;
use crate::adapters::inbound::topbar::trigger_icon_pop;
use crate::domain::topbar::TrayItem;
use common::constants::topbar::{
    TRAY_BOX_H_PADDING, TRAY_CELL_SPACING, TRAY_COMPACT_ICON_COUNT, TRAY_FALLBACK_CELL_WIDTH,
};
use common::enums::TraySyncMode;
use gtk4::prelude::*;
use render::{build_tray_button, compact_row_width, full_row_width, update_tray_button};
use std::collections::HashMap;

fn natural_width<W: IsA<gtk4::Widget>>(widget: &W) -> i32 {
    widget.measure(gtk4::Orientation::Horizontal, -1).1
}

impl TrayController {
    pub(super) fn visible_icon_count(&self, width: i32) -> usize {
        let count = self.item_count.get();
        let compact_count = count.min(TRAY_COMPACT_ICON_COUNT);
        if width >= self.full_width.get() {
            return count;
        }
        if width <= self.compact_width.get() {
            return compact_count;
        }
        let fixed_width = self.temperature_width.get() + TRAY_CELL_SPACING + self.ime_width.get();
        let budget = width - TRAY_BOX_H_PADDING - fixed_width;
        let per_icon = self.icon_width.get() + TRAY_CELL_SPACING;
        if budget <= 0 || per_icon <= 0 {
            return compact_count;
        }
        ((budget / per_icon) as usize).clamp(compact_count, count)
    }
    fn apply_visible_count(&self, visible: usize) {
        let start = self.item_count.get().saturating_sub(visible);
        for (index, btn) in self.buttons.borrow().iter().enumerate() {
            btn.set_visible(index >= start);
        }
    }
    pub(super) fn sync_items(&self, items: &[TrayItem], mode: TraySyncMode) {
        let old_items = self.snapshot.borrow();
        let mut buttons = self.buttons.borrow_mut();
        let mut widths = self.icon_widths.borrow_mut();

        let mut old_positions: HashMap<(String, String), usize> =
            HashMap::with_capacity(old_items.len());
        for (index, item) in old_items.iter().enumerate() {
            old_positions.insert((item.service.clone(), item.path.clone()), index);
        }
        let mut new_keys: HashMap<(String, String), usize> = HashMap::with_capacity(items.len());
        for (index, item) in items.iter().enumerate() {
            new_keys.insert((item.service.clone(), item.path.clone()), index);
        }

        let mut next_buttons = Vec::with_capacity(items.len());
        let mut next_widths = Vec::with_capacity(items.len());
        let mut new_buttons = Vec::new();

        for item in items {
            let key = (item.service.clone(), item.path.clone());
            if let Some(&index) = old_positions.get(&key) {
                let old = &old_items[index];
                let btn = buttons[index].clone();
                let icon_changed = old.icon_name != item.icon_name;
                if icon_changed || old.title != item.title {
                    let icon_sync = if icon_changed {
                        common::enums::TrayIconSync::Changed
                    } else {
                        common::enums::TrayIconSync::Unchanged
                    };
                    update_tray_button(&btn, item, icon_sync);
                }
                let width = if icon_changed {
                    let measured = natural_width(&btn);
                    if measured > 0 {
                        measured
                    } else {
                        self.icon_width.get().max(1)
                    }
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
                let measured = natural_width(&btn);
                let width = if measured > 0 {
                    measured
                } else {
                    TRAY_FALLBACK_CELL_WIDTH
                };
                next_buttons.push(btn.clone());
                next_widths.push(width);
                if mode == TraySyncMode::Live {
                    new_buttons.push(btn);
                }
            }
        }

        for (index, item) in old_items.iter().enumerate() {
            let key = (item.service.clone(), item.path.clone());
            if !new_keys.contains_key(&key) {
                self.widget.remove(&buttons[index]);
            }
        }

        let old_survivors: Vec<(String, String)> = old_items
            .iter()
            .map(|item| (item.service.clone(), item.path.clone()))
            .filter(|key| new_keys.contains_key(key))
            .collect();
        let new_order: Vec<(String, String)> = items
            .iter()
            .map(|item| (item.service.clone(), item.path.clone()))
            .collect();
        if old_survivors != new_order {
            self.generation.set(self.generation.get().wrapping_add(1));
            for (index, btn) in next_buttons.iter().enumerate() {
                let after: Option<&gtk4::Button> = if index == 0 {
                    None
                } else {
                    Some(&next_buttons[index - 1])
                };
                self.widget.reorder_child_after(btn, after);
            }
        }

        let icon_width = next_widths
            .iter()
            .copied()
            .find(|width| *width > 0)
            .unwrap_or(TRAY_FALLBACK_CELL_WIDTH);
        for width in next_widths.iter_mut() {
            if *width <= 0 {
                *width = icon_width;
            }
        }

        let temperature_width = {
            let width = natural_width(&self.temperature);
            if width > 0 {
                width
            } else {
                TRAY_FALLBACK_CELL_WIDTH
            }
        };
        let ime_width = {
            let width = natural_width(&self.ime);
            if width > 0 {
                width
            } else {
                TRAY_FALLBACK_CELL_WIDTH
            }
        };
        let fixed_width = temperature_width + TRAY_CELL_SPACING + ime_width;
        let was_compact = self.target_width.get() <= self.compact_width.get();
        let compact = compact_row_width(items.len(), icon_width, fixed_width);
        let full = full_row_width(items.len(), icon_width, fixed_width);
        self.icon_width.set(icon_width);
        self.temperature_width.set(temperature_width);
        self.ime_width.set(ime_width);
        self.compact_width.set(compact);
        self.full_width.set(full);
        self.item_count.set(items.len());

        drop(old_items);
        *self.snapshot.borrow_mut() = items.to_vec();
        *buttons = next_buttons;
        *widths = next_widths;
        drop(buttons);
        drop(widths);

        let visible = if was_compact {
            self.target_width.set(compact);
            items.len().min(TRAY_COMPACT_ICON_COUNT)
        } else {
            self.target_width.set(full);
            items.len()
        };
        self.visible_count.set(visible);
        self.apply_visible_count(visible);
        for btn in new_buttons {
            if btn.is_visible() {
                btn.set_width_request(-1);
                trigger_icon_pop(btn.upcast_ref::<gtk4::Widget>());
            }
        }
    }
}
