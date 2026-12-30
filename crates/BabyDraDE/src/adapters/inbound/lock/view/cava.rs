use common::constants::lock::{
    LOCK_BLACK_CAVA_OPACITY, LOCK_CAVA_BAR_SLOT_WIDTH, LOCK_CAVA_FALLBACK_WIDTH,
    LOCK_CAVA_FRAMERATE, LOCK_CAVA_MAX_BARS, LOCK_CAVA_MIN_BARS, LOCK_CAVA_OPACITY,
    LOCK_CAVA_POLL_INTERVAL, LOCK_CAVA_STARTUP_TIMEOUT,
};
use gtk4::glib;
use gtk4::prelude::*;
use services::cava::{CavaConfig, CavaService};
use services::config::load_lockscreen_config;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

fn bars_for_width(width: i32) -> usize {
    let bars = width / LOCK_CAVA_BAR_SLOT_WIDTH;
    (bars.clamp(
        i32::try_from(LOCK_CAVA_MIN_BARS).unwrap_or(0),
        i32::try_from(LOCK_CAVA_MAX_BARS).unwrap_or(0),
    ) as usize)
        .max(LOCK_CAVA_MIN_BARS)
}

fn spawn_bars_for_width(monitor_width: i32) -> usize {
    let width = if monitor_width > 0 {
        monitor_width
    } else {
        LOCK_CAVA_FALLBACK_WIDTH
    };
    bars_for_width(width)
}

fn level_at(levels: &[f32], slot: usize, slots: usize) -> f32 {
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

fn bar_height(level: f32, max_height: f32) -> f64 {
    if level <= 0.0 || max_height <= 0.0 {
        return 0.0;
    }
    (level * max_height).clamp(2.0, max_height) as f64
}

fn bar_height_cap(area_height: f32, card_bottom_y: f32) -> f32 {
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
    let slot_width = width as f64 / slots as f64;
    let bar_width = (slot_width * 0.7).max(1.0);
    let bottom = height as f64;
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

fn black_bar_cap(height: i32) -> f32 {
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

fn setup_poll(
    service: CavaService,
    levels: Rc<RefCell<Vec<f32>>>,
    bottom: gtk4::DrawingArea,
    black: gtk4::DrawingArea,
) {
    let mut service = Some(service);
    let mut shown = false;
    let started = Instant::now();
    glib::timeout_add_local(LOCK_CAVA_POLL_INTERVAL, move || {
        if bottom.root().is_none() && black.root().is_none() {
            service.take();
            return glib::ControlFlow::Break;
        }
        let Some(active) = service.as_ref() else {
            return glib::ControlFlow::Break;
        };
        if !active.is_running() {
            levels.borrow_mut().clear();
            shown = false;
            bottom.set_visible(false);
            service.take();
            return glib::ControlFlow::Break;
        }
        if let Some(frame) = active.latest() {
            let frame_width = bottom.width().max(black.width());
            *levels.borrow_mut() = frame.downsampled(bars_for_width(frame_width));
            if !shown {
                shown = true;
                bottom.set_visible(true);
            }
            bottom.queue_draw();
            black.queue_draw();
            return glib::ControlFlow::Continue;
        }
        if !shown && started.elapsed() >= LOCK_CAVA_STARTUP_TIMEOUT {
            bottom.set_visible(false);
            service.take();
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
}

pub(super) struct LockCavaSource {
    levels: Rc<RefCell<Vec<f32>>>,
}

impl LockCavaSource {
    pub(super) fn new() -> Self {
        Self {
            levels: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub(super) fn start(
        &self,
        monitor_width: i32,
        bottom: gtk4::DrawingArea,
        black: gtk4::DrawingArea,
    ) -> bool {
        if !load_lockscreen_config().cava_enabled {
            return false;
        }
        if !services::cava::is_available() {
            return false;
        }

        let mut builder = CavaConfig::builder();
        builder.bars(spawn_bars_for_width(monitor_width));
        builder.framerate(LOCK_CAVA_FRAMERATE);
        let Ok(config) = builder.build() else {
            return false;
        };
        let Ok(service) = CavaService::spawn(config) else {
            return false;
        };

        setup_poll(service, self.levels.clone(), bottom, black);
        true
    }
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

pub(super) fn build_bottom_bar(card: &gtk4::Box, source: &LockCavaSource) -> gtk4::DrawingArea {
    let area = cava_area(LOCK_CAVA_OPACITY);
    let card = card.clone();
    let levels = source.levels.clone();
    area.set_draw_func(move |area, ctx, width, height| {
        draw_bottom_bars(area, &card, &levels, ctx, width, height);
    });
    area
}

pub(super) fn build_black_bar(source: &LockCavaSource) -> gtk4::DrawingArea {
    let area = cava_area(LOCK_BLACK_CAVA_OPACITY);
    area.set_visible(true);
    let levels = source.levels.clone();
    area.set_draw_func(move |_, ctx, width, height| {
        draw_black_bars(&levels, ctx, width, height);
    });
    area
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_for_width_clamps_to_supported_range() {
        assert_eq!(bars_for_width(0), LOCK_CAVA_MIN_BARS);
        assert_eq!(bars_for_width(-10), LOCK_CAVA_MIN_BARS);
        assert_eq!(bars_for_width(800), 33);
        assert_eq!(bars_for_width(1920), 80);
        assert_eq!(bars_for_width(4000), 166);
        assert_eq!(bars_for_width(8000), LOCK_CAVA_MAX_BARS);
    }

    #[test]
    fn bar_count_scales_across_resolutions() {
        let cases = [
            (320, 32),
            (640, 32),
            (800, 33),
            (1024, 42),
            (1280, 53),
            (1366, 56),
            (1600, 66),
            (1920, 80),
            (2560, 106),
            (3440, 143),
            (3840, 160),
            (5120, 213),
            (7680, 256),
        ];
        for (width, expected) in cases {
            assert_eq!(
                bars_for_width(width),
                expected,
                "width {width} should spawn {expected} bars"
            );
            assert_eq!(
                spawn_bars_for_width(width),
                expected,
                "spawn count for width {width} should match draw count"
            );
        }

        for width in [
            768, 800, 1024, 1280, 1366, 1600, 1920, 2560, 3440, 3840, 5120, 7680,
        ] {
            let bars = bars_for_width(width) as f64;
            let slot_width = width as f64 / bars;
            assert!(
                (20.0..=32.0).contains(&slot_width),
                "width {width}: slot width {slot_width} outside 20..=32"
            );
        }
    }

    #[test]
    fn spawn_count_falls_back_when_monitor_width_is_unknown() {
        assert_eq!(
            spawn_bars_for_width(0),
            bars_for_width(LOCK_CAVA_FALLBACK_WIDTH)
        );
        assert_eq!(
            spawn_bars_for_width(-10),
            bars_for_width(LOCK_CAVA_FALLBACK_WIDTH)
        );
        assert_eq!(spawn_bars_for_width(1920), 80);
    }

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
