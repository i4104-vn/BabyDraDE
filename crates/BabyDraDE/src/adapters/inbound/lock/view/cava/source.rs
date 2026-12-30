use common::constants::lock::{
    LOCK_CAVA_BAR_SLOT_WIDTH, LOCK_CAVA_FALLBACK_WIDTH, LOCK_CAVA_FRAMERATE, LOCK_CAVA_MAX_BARS,
    LOCK_CAVA_MIN_BARS, LOCK_CAVA_POLL_INTERVAL, LOCK_CAVA_STARTUP_TIMEOUT,
};
use gtk4::glib;
use gtk4::prelude::*;
use services::cava::{CavaConfig, CavaService};
use services::config::load_lockscreen_config;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

pub(super) fn bars_for_width(width: i32) -> usize {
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

pub(in crate::adapters::inbound::lock) struct LockCavaSource {
    levels: Rc<RefCell<Vec<f32>>>,
}

impl LockCavaSource {
    pub(in crate::adapters::inbound::lock) fn new() -> Self {
        Self {
            levels: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub(super) fn levels(&self) -> Rc<RefCell<Vec<f32>>> {
        self.levels.clone()
    }

    pub(in crate::adapters::inbound::lock) fn start(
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
            let slot_width = f64::from(width) / bars;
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
}
