use super::TrayController;
use animation::gtk::{play, PlayOptions};
use common::constants::topbar::{
    TRAY_BOX_H_PADDING, TRAY_CELL_SPACING, TRAY_COMPACT_ICON_COUNT, TRAY_EXPAND_STAGGER_MS,
    TRAY_FALLBACK_CELL_WIDTH,
};
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

fn play_expand_step(
    button: &gtk4::Button,
    natural: i32,
    generation: u64,
    gen_state: &Rc<Cell<u64>>,
    step: usize,
) {
    let button = button.clone();
    let gen_state = gen_state.clone();
    glib::timeout_add_local(
        Duration::from_millis(TRAY_EXPAND_STAGGER_MS * step as u64),
        move || {
            if gen_state.get() != generation {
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

fn play_collapse_step(
    button: &gtk4::Button,
    natural: i32,
    generation: u64,
    gen_state: &Rc<Cell<u64>>,
) {
    let requested = button.width_request();
    let from = if requested > 0 { requested } else { natural };
    let gen_state = gen_state.clone();
    let finishing = button.clone();
    let cancelled = button.clone();
    button.set_size_request(from.max(0), -1);
    play(
        button.upcast_ref::<gtk4::Widget>(),
        crate::domain::motion::tray_width_collapse(from, 0),
        PlayOptions::new()
            .on_complete(move || {
                finishing.set_size_request(0, -1);
                if gen_state.get() != generation {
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

    pub(super) fn apply_visible_count(&self, visible: usize) {
        let start = self.item_count.get().saturating_sub(visible);
        for (index, btn) in self.buttons.borrow().iter().enumerate() {
            btn.set_visible(index >= start);
        }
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
        if desired > current {
            for step in 0..desired - current {
                let index = count.saturating_sub(desired) + step;
                let Some(button) = buttons.get(index) else {
                    break;
                };
                let natural = widths
                    .get(index)
                    .copied()
                    .unwrap_or(TRAY_FALLBACK_CELL_WIDTH)
                    .max(0);
                play_expand_step(button, natural, generation, &self.generation, step);
            }
        } else {
            for step in 0..current - desired {
                let index = count.saturating_sub(current) + step;
                let Some(button) = buttons.get(index) else {
                    break;
                };
                if !button.is_visible() {
                    continue;
                }
                let natural = widths
                    .get(index)
                    .copied()
                    .unwrap_or(TRAY_FALLBACK_CELL_WIDTH)
                    .max(0);
                play_collapse_step(button, natural, generation, &self.generation);
            }
        }
    }
}
