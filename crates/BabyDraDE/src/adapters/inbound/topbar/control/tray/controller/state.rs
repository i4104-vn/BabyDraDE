use super::super::widgets::{ime, render, temperature};
use crate::adapters::inbound::topbar::control::layout::active_window_changed;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::TopbarPreload;
use crate::domain::topbar::TrayItem;
use animation::gtk::{play, PlayOptions};
use common::constants::topbar::{TRAY_EXPAND_STAGGER_MS, TRAY_FALLBACK_CELL_WIDTH};
use common::enums::TraySyncMode;
use gtk4::glib;
use gtk4::prelude::*;
use render::build_tray_container;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use ui_kit::overlay::context_menu;

#[derive(Clone)]
pub(in crate::adapters::inbound::topbar::control) struct TrayController {
    pub(super) widget: gtk4::Box,
    pub(super) window: gtk4::ApplicationWindow,
    pub(super) snapshot: Rc<RefCell<Vec<TrayItem>>>,
    pub(super) buttons: Rc<RefCell<Vec<gtk4::Button>>>,
    pub(super) icon_widths: Rc<RefCell<Vec<i32>>>,
    pub(super) temperature: gtk4::Button,
    pub(super) ime: gtk4::Button,
    pub(super) item_count: Rc<Cell<usize>>,
    pub(super) icon_width: Rc<Cell<i32>>,
    pub(super) temperature_width: Rc<Cell<i32>>,
    pub(super) ime_width: Rc<Cell<i32>>,
    pub(super) compact_width: Rc<Cell<i32>>,
    pub(super) full_width: Rc<Cell<i32>>,
    pub(super) target_width: Rc<Cell<i32>>,
    pub(super) visible_count: Rc<Cell<usize>>,
    pub(super) generation: Rc<Cell<u64>>,
    pub(super) reader: Arc<dyn TopbarReadPort>,
    pub(super) commands: Arc<dyn TopbarCommandPort>,
    pub(super) last_active_window: Rc<RefCell<Option<(String, String)>>>,
}

impl TrayController {
    pub(in crate::adapters::inbound::topbar::control) fn new(
        window: &gtk4::ApplicationWindow,
        preload: &TopbarPreload,
        initial_items: &[TrayItem],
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
        controller.sync_items(initial_items, TraySyncMode::Initial);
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
}
