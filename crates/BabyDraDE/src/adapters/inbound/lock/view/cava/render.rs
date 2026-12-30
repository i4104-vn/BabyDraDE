use super::source::{bars_for_width, LockCavaSource};
use common::constants::lock::{LOCK_BLACK_CAVA_OPACITY, LOCK_CAVA_OPACITY};
use gtk4::prelude::*;
use std::cell::RefCell;

pub(super) fn level_at(levels: &[f32], slot: usize, slots: usize) -> f32 {
    if levels.is_empty() || slots == 0 {
        return 0.0;
    }
    let index = (slot * levels.len() / slots).min(levels.len() - 1);
    let level = levels[index];
    if level.is_finite() {
        level.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub(super) fn bar_height(level: f32, max_height: f32) -> f64 {
    if level <= 0.0 || max_height <= 0.0 {
        return 0.0;
    }
    f64::from((level * max_height).clamp(2.0, max_height))
}

pub(super) fn bar_height_cap(area_height: f32, card_bottom_y: f32) -> f32 {
    (area_height - card_bottom_y).max(0.0)
}

fn max_bar_height(area: &gtk4::DrawingArea, card: &gtk4::Box, height: i32) -> f32 {
    let card_bottom = gtk4::graphene::Point::new(0.0, card.height() as f32);
    let Some(point) = card.compute_point(area, &card_bottom) else {
        return 0.0;
    };
    bar_height_cap(height as f32, point.y())
}

fn bar_path(ctx: &gtk4::cairo::Context, x: f64, width: f64, top: f64, bottom: f64) {
    let radius = (width / 2.0).min(4.0).min((bottom - top) / 2.0).max(0.0);
    ctx.move_to(x, bottom);
    ctx.line_to(x, top + radius);
    ctx.arc(
        x + radius,
        top + radius,
        radius,
        std::f64::consts::PI,
        1.5 * std::f64::consts::PI,
    );
    ctx.line_to(x + width - radius, top);
    ctx.arc(
        x + width - radius,
        top + radius,
        radius,
        -0.5 * std::f64::consts::PI,
        0.0,
    );
    ctx.line_to(x + width, bottom);
    ctx.close_path();
}

fn draw_levels(
    ctx: &gtk4::cairo::Context,
    width: i32,
    height: i32,
    levels: &[f32],
    max_height: f32,
    rgba: (f64, f64, f64, f64),
) {
    if width <= 0 || height <= 0 || max_height <= 0.0 || levels.is_empty() {
        return;
    }

    let slots = bars_for_width(width);
    let slot_width = f64::from(width) / slots as f64;
    let bar_width = (slot_width * 0.7).max(1.0);
    let bottom = f64::from(height);
    ctx.set_source_rgba(rgba.0, rgba.1, rgba.2, rgba.3);
    for slot in 0..slots {
        let bar_height = bar_height(level_at(levels, slot, slots), max_height);
        if bar_height <= 0.0 {
            continue;
        }
        let x = slot as f64 * slot_width + (slot_width - bar_width) / 2.0;
        bar_path(ctx, x, bar_width, bottom - bar_height, bottom);
        let _ = ctx.fill();
    }
}

fn draw_bottom_bars(
    area: &gtk4::DrawingArea,
    card: &gtk4::Box,
    levels: &RefCell<Vec<f32>>,
    ctx: &gtk4::cairo::Context,
    width: i32,
    height: i32,
) {
    if width <= 0 || height <= 0 {
        return;
    }
    let max_height = max_bar_height(area, card, height);
    let levels = levels.borrow();
    draw_levels(
        ctx,
        width,
        height,
        &levels,
        max_height,
        (1.0, 1.0, 1.0, 0.9),
    );
}

pub(super) fn black_bar_cap(height: i32) -> f32 {
    (height as f32 / 2.0).max(0.0)
}

fn draw_black_bars(
    levels: &RefCell<Vec<f32>>,
    ctx: &gtk4::cairo::Context,
    width: i32,
    height: i32,
) {
    if width <= 0 || height <= 0 {
        return;
    }
    let levels = levels.borrow();
    draw_levels(
        ctx,
        width,
        height,
        &levels,
        black_bar_cap(height),
        (0.62, 0.62, 0.62, 0.85),
    );
}

fn cava_area(opacity: f64) -> gtk4::DrawingArea {
    let area = gtk4::DrawingArea::new();
    area.set_opacity(opacity);
    area.set_can_target(false);
    area.set_can_focus(false);
    area.set_hexpand(true);
    area.set_vexpand(true);
    area.set_halign(gtk4::Align::Fill);
    area.set_valign(gtk4::Align::Fill);
    area.set_visible(false);
    area
}

pub(in crate::adapters::inbound::lock) fn build_bottom_bar(
    card: &gtk4::Box,
    source: &LockCavaSource,
) -> gtk4::DrawingArea {
    let area = cava_area(LOCK_CAVA_OPACITY);
    let card = card.clone();
    let levels = source.levels();
    area.set_draw_func(move |area, ctx, width, height| {
        draw_bottom_bars(area, &card, &levels, ctx, width, height);
    });
    area
}

pub(in crate::adapters::inbound::lock) fn build_black_bar(
    source: &LockCavaSource,
) -> gtk4::DrawingArea {
    let area = cava_area(LOCK_BLACK_CAVA_OPACITY);
    area.set_visible(true);
    let levels = source.levels();
    area.set_draw_func(move |_, ctx, width, height| {
        draw_black_bars(&levels, ctx, width, height);
    });
    area
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_at_maps_slots_onto_levels() {
        let levels = [0.0, 0.5, 1.0];
        assert_eq!(level_at(&levels, 0, 3), 0.0);
        assert_eq!(level_at(&levels, 1, 3), 0.5);
        assert_eq!(level_at(&levels, 2, 3), 1.0);
        assert_eq!(level_at(&levels, 0, 6), 0.0);
        assert_eq!(level_at(&levels, 2, 6), 0.5);
        assert_eq!(level_at(&levels, 5, 6), 1.0);
        assert_eq!(level_at(&[], 0, 4), 0.0);
        assert_eq!(level_at(&levels, 0, 0), 0.0);
        assert_eq!(level_at(&[f32::NAN], 0, 1), 0.0);
    }

    #[test]
    fn bar_height_never_exceeds_card_cap() {
        assert_eq!(bar_height(0.0, 200.0), 0.0);
        assert_eq!(bar_height(0.5, 200.0), 100.0);
        assert_eq!(bar_height(1.0, 200.0), 200.0);
        assert_eq!(bar_height(0.001, 200.0), 2.0);
        assert_eq!(bar_height(1.0, 0.0), 0.0);
        assert_eq!(bar_height_cap(800.0, 650.0), 150.0);
        assert_eq!(bar_height_cap(800.0, 900.0), 0.0);
    }

    #[test]
    fn black_bar_cap_is_half_the_screen_height() {
        assert_eq!(black_bar_cap(1080), 540.0);
        assert_eq!(black_bar_cap(720), 360.0);
        assert_eq!(black_bar_cap(0), 0.0);
        assert_eq!(black_bar_cap(-100), 0.0);
    }
}
