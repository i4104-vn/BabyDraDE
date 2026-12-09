use super::{ime, menu, render, temperature};
use crate::adapters::inbound::topbar::control::active_window_changed;
use crate::adapters::inbound::topbar::trigger_icon_pop;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::TopbarPreload;
use crate::domain::topbar::TrayItem;
use animation::gtk::{play, PlayOptions};
use common::constants::topbar::{
    TRAY_BOX_H_PADDING, TRAY_CELL_SPACING, TRAY_COMPACT_ICON_COUNT, TRAY_EXPAND_STAGGER_MS,
    TRAY_FALLBACK_CELL_WIDTH,
};
use common::enums::TraySyncMode;
use gtk4::glib;
use gtk4::prelude::*;
use render::{
    build_tray_button, build_tray_container, compact_row_width, full_row_width, update_tray_button,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use ui_kit::overlay::context_menu;

fn natural_width<W: IsA<gtk4::Widget>>(widget: &W) -> i32 {
    widget.measure(gtk4::Orientation::Horizontal, -1).1
}

#[derive(Clone)]
pub(in crate::adapters::inbound::topbar::control) struct TrayController {
    widget: gtk4::Box,
    window: gtk4::ApplicationWindow,
    snapshot: Rc<RefCell<Vec<TrayItem>>>,
    buttons: Rc<RefCell<Vec<gtk4::Button>>>,
    icon_widths: Rc<RefCell<Vec<i32>>>,
    temperature: gtk4::Button,
    ime: gtk4::Button,
    item_count: Rc<Cell<usize>>,
    icon_width: Rc<Cell<i32>>,
    temperature_width: Rc<Cell<i32>>,
    ime_width: Rc<Cell<i32>>,
    compact_width: Rc<Cell<i32>>,
    full_width: Rc<Cell<i32>>,
    target_width: Rc<Cell<i32>>,
    visible_count: Rc<Cell<usize>>,
    generation: Rc<Cell<u64>>,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
    last_active_window: Rc<RefCell<Option<(String, String)>>>,
}

impl TrayController {
    pub(in crate::adapters::inbound::topbar::control) fn new(
        window: &gtk4::ApplicationWindow,
        preload: &TopbarPreload,
        reader: Arc<dyn TopbarReadPort>,
        commands: Arc<dyn TopbarCommandPort>,
    ) -> Self {
        let widget = build_tray_container();
        let temperature = temperature::create_temperature_widget(
            preload.tray_cpu_temp,
            &preload.tray_temps,
            reader.clone(),
        );
        let ime = ime::create_ime_widget(commands.clone());
        widget.append(&ime);
        widget.append(&temperature);
        let controller = Self {
            widget,
            window: window.clone(),
            snapshot: Rc::new(RefCell::new(Vec::new())),
            buttons: Rc::new(RefCell::new(Vec::new())),
            icon_widths: Rc::new(RefCell::new(Vec::new())),
            temperature,
            ime,
            item_count: Rc::new(Cell::new(0)),
            icon_width: Rc::new(Cell::new(0)),
            temperature_width: Rc::new(Cell::new(0)),
            ime_width: Rc::new(Cell::new(0)),
            compact_width: Rc::new(Cell::new(0)),
            full_width: Rc::new(Cell::new(0)),
            target_width: Rc::new(Cell::new(0)),
            visible_count: Rc::new(Cell::new(0)),
            generation: Rc::new(Cell::new(0)),
            reader: reader.clone(),
            commands: commands.clone(),
            last_active_window: Rc::new(RefCell::new(None)),
        };
        let initial_items = reader.tray_items();
        controller.sync_items(&initial_items, TraySyncMode::Initial);
        let compact = controller.compact_width();
        controller.target_width.set(compact);
        let refresh = controller.clone();
        glib::timeout_add_local(Duration::from_millis(500), move || {
            let changed =
                active_window_changed(&refresh.last_active_window, refresh.reader.as_ref());
            if context_menu::any_open() && changed {
                context_menu::dismiss_all();
            }
            let items = refresh.reader.tray_items();
            if *refresh.snapshot.borrow() != items {
                refresh.sync_items(&items, TraySyncMode::Live);
            }
            glib::ControlFlow::Continue
        });
        controller
    }
    pub(in crate::adapters::inbound::topbar::control) fn widget(&self) -> &gtk4::Box {
        &self.widget
    }
    pub(in crate::adapters::inbound::topbar::control) fn icon_count(&self) -> usize {
        self.item_count.get()
    }
    pub(in crate::adapters::inbound::topbar::control) fn compact_width(&self) -> i32 {
        self.compact_width.get()
    }
    pub(in crate::adapters::inbound::topbar::control) fn full_width(&self) -> i32 {
        self.full_width.get()
    }
    pub(in crate::adapters::inbound::topbar::control) fn set_target_width(&self, width: i32) {
        let width = width.max(0);
        let desired = self.visible_icon_count(width);
        let current = self.visible_count.get();
        if desired == current {
            return;
        }
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        self.target_width.set(width);
        self.visible_count.set(desired);
        let count = self.item_count.get();
        let buttons = self.buttons.borrow();
        let widths = self.icon_widths.borrow();
        let generation_state = self.generation.clone();
        if desired > current {
            for step in 0..desired - current {
                let index = count.saturating_sub(desired) + step;
                let Some(button) = buttons.get(index) else {
                    break;
                };
                let button = button.clone();
                let natural = widths
                    .get(index)
                    .copied()
                    .unwrap_or(TRAY_FALLBACK_CELL_WIDTH)
                    .max(0);
                let gen = generation_state.clone();
                glib::timeout_add_local(
                    Duration::from_millis(TRAY_EXPAND_STAGGER_MS * step as u64),
                    move || {
                        if gen.get() != generation {
                            return glib::ControlFlow::Break;
                        }
                        button.set_visible(true);
                        button.set_width_request(0);
                        button.set_size_request(natural, -1);
                        let finished = button.clone();
                        let cancelled = button.clone();
                        play(
                            button.upcast_ref::<gtk4::Widget>(),
                            crate::domain::motion::tray_width_expand(0, natural),
                            PlayOptions::new()
                                .on_complete(move || {
                                    finished.set_size_request(natural, -1);
                                })
                                .on_cancel(move || {
                                    cancelled.set_size_request(0, -1);
                                    cancelled.set_opacity(1.0);
                                }),
                        );
                        glib::ControlFlow::Break
                    },
                );
            }
        } else {
            for step in 0..current - desired {
                let index = count.saturating_sub(current) + step;
                let Some(button) = buttons.get(index) else {
                    break;
                };
                let button = button.clone();
                if !button.is_visible() {
                    continue;
                }
                let natural = widths
                    .get(index)
                    .copied()
                    .unwrap_or(TRAY_FALLBACK_CELL_WIDTH)
                    .max(0);
                let requested = button.width_request();
                let from = if requested > 0 { requested } else { natural };
                let gen = generation_state.clone();
                let finishing = button.clone();
                let cancelled = button.clone();
                button.set_size_request(from.max(0), -1);
                play(
                    button.upcast_ref::<gtk4::Widget>(),
                    crate::domain::motion::tray_width_collapse(from, 0),
                    PlayOptions::new()
                        .on_complete(move || {
                            finishing.set_size_request(0, -1);
                            if gen.get() != generation {
                                return;
                            }
                            finishing.set_visible(false);
                        })
                        .on_cancel(move || {
                            cancelled.set_size_request(from.max(0), -1);
                            cancelled.set_opacity(1.0);
                        }),
                );
            }
        }
    }
    fn visible_icon_count(&self, width: i32) -> usize {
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
    fn sync_items(&self, items: &[TrayItem], mode: TraySyncMode) {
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
                    update_tray_button(&btn, item, icon_changed);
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
