use std::cell::{Cell, RefCell};

use std::rc::Rc;

use std::time::Duration;

use gtk4::glib;

use gtk4::prelude::*;

use services::tray::{get_tray_items, TrayItem};

use render::{
    build_tray_button, build_tray_container, compact_row_width, full_row_width, COMPACT_ICON_COUNT,
};

mod ime;

mod menu;

mod render;

mod temperature;

const EXPAND_DURATION_MS: u64 = 180;

const COLLAPSE_DURATION_MS: u64 = 150;

const EXPAND_STAGGER_MS: u64 = 35;

thread_local! {
    static LAST_ACTIVE_WINDOW: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

fn active_window_changed() -> bool {
    let current = services::system::get_active_window().map(|info| (info.app_id, info.title));
    LAST_ACTIVE_WINDOW.with(|last| {
        let mut last = last.borrow_mut();
        let changed = last.as_ref() != current.as_ref();
        *last = current;
        changed
    })
}

fn natural_width<W: IsA<gtk4::Widget>>(widget: &W) -> i32 {
    widget.measure(gtk4::Orientation::Horizontal, -1).1
}

#[derive(Clone)]
pub(super) struct TrayController {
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
}

impl TrayController {
    pub(super) fn new(window: &gtk4::ApplicationWindow) -> Self {
        let widget = build_tray_container();
        let temperature = temperature::create_temperature_widget();
        let ime = ime::create_ime_widget();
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
        };
        let initial_items = get_tray_items();
        controller.rebuild(&initial_items);
        let compact = controller.compact_width();
        controller.target_width.set(compact);
        let refresh = controller.clone();
        glib::timeout_add_local(Duration::from_millis(500), move || {
            if active_window_changed() {
                ui_kit::overlay::context_menu::dismiss_all();
            }
            let items = get_tray_items();
            if *refresh.snapshot.borrow() != items {
                refresh.rebuild(&items);
            }
            glib::ControlFlow::Continue
        });
        controller
    }
    pub(super) fn widget(&self) -> &gtk4::Box {
        &self.widget
    }
    pub(super) fn icon_count(&self) -> usize {
        self.item_count.get()
    }
    pub(super) fn compact_width(&self) -> i32 {
        self.compact_width.get()
    }
    pub(super) fn full_width(&self) -> i32 {
        self.full_width.get()
    }
    pub(super) fn set_target_width(&self, width: i32) {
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
                    .unwrap_or(render::FALLBACK_CELL_WIDTH)
                    .max(0);
                let gen = generation_state.clone();
                glib::timeout_add_local(
                    Duration::from_millis(EXPAND_STAGGER_MS * step as u64),
                    move || {
                        if gen.get() != generation {
                            return glib::ControlFlow::Break;
                        }
                        button.set_visible(true);
                        button.set_width_request(0);
                        animation_gtk::animate_width(
                            button.upcast_ref::<gtk4::Widget>(),
                            0,
                            natural,
                            EXPAND_DURATION_MS,
                            || {},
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
                    .unwrap_or(render::FALLBACK_CELL_WIDTH)
                    .max(0);
                let requested = button.width_request();
                let from = if requested > 0 { requested } else { natural };
                let gen = generation_state.clone();
                let finishing = button.clone();
                animation_gtk::animate_width(
                    button.upcast_ref::<gtk4::Widget>(),
                    from,
                    0,
                    COLLAPSE_DURATION_MS,
                    move || {
                        if gen.get() != generation {
                            return;
                        }
                        finishing.set_visible(false);
                    },
                );
            }
        }
    }
    fn visible_icon_count(&self, width: i32) -> usize {
        let count = self.item_count.get();
        let compact_count = count.min(COMPACT_ICON_COUNT);
        if width >= self.full_width.get() {
            return count;
        }
        if width <= self.compact_width.get() {
            return compact_count;
        }
        let fixed_width =
            self.temperature_width.get() + render::TRAY_CELL_SPACING + self.ime_width.get();
        let budget = width - render::TRAY_BOX_H_PADDING - fixed_width;
        let per_icon = self.icon_width.get() + render::TRAY_CELL_SPACING;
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
    fn rebuild(&self, items: &[TrayItem]) {
        self.generation.set(self.generation.get().wrapping_add(1));
        for btn in self.buttons.borrow_mut().drain(..) {
            self.widget.remove(&btn);
        }
        let mut created = Vec::with_capacity(items.len());
        for item in items {
            let btn = build_tray_button(item);
            menu::attach_tray_click_gesture(&btn, item, &self.window);
            created.push(btn);
        }
        for btn in created.iter().rev() {
            self.widget.prepend(btn);
        }
        let measured: Vec<i32> = created.iter().map(natural_width).collect();
        let icon_width = measured
            .iter()
            .copied()
            .find(|width| *width > 0)
            .unwrap_or(render::FALLBACK_CELL_WIDTH);
        let widths = measured
            .into_iter()
            .map(|width| if width > 0 { width } else { icon_width })
            .collect();
        *self.icon_widths.borrow_mut() = widths;
        *self.buttons.borrow_mut() = created;
        let temperature_width = {
            let width = natural_width(&self.temperature);
            if width > 0 {
                width
            } else {
                render::FALLBACK_CELL_WIDTH
            }
        };
        let ime_width = {
            let width = natural_width(&self.ime);
            if width > 0 {
                width
            } else {
                render::FALLBACK_CELL_WIDTH
            }
        };
        let fixed_width = temperature_width + render::TRAY_CELL_SPACING + ime_width;
        self.icon_width.set(icon_width);
        self.temperature_width.set(temperature_width);
        self.ime_width.set(ime_width);
        self.compact_width
            .set(compact_row_width(items.len(), icon_width, fixed_width));
        self.full_width
            .set(full_row_width(items.len(), icon_width, fixed_width));
        self.item_count.set(items.len());
        *self.snapshot.borrow_mut() = items.to_vec();
        let visible = if self.target_width.get() == 0 {
            items.len().min(COMPACT_ICON_COUNT)
        } else {
            self.visible_count.get().min(items.len())
        };
        self.visible_count.set(visible);
        self.apply_visible_count(visible);
    }
}
