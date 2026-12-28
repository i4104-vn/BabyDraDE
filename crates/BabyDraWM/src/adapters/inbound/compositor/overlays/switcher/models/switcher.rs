use animation::SwitcherMotion;
use common::{Easing, HOVER_DURATION, SWITCHER_SCROLL_DURATION};
use gtk4::gdk_pixbuf::Pixbuf;
use smithay::{backend::renderer::element::memory::MemoryRenderBuffer, desktop::Window};
use std::time::{Duration, Instant};

pub(crate) type RenderKey = (Instant, usize, Option<usize>, usize, u64, u64, u64, u64);

#[derive(Default)]
pub(crate) struct SwitcherOverlay {
    pub(crate) fg_buffer: Option<MemoryRenderBuffer>,
    pub(crate) fg_region: Option<(i32, i32, i32, i32)>,
    pub(crate) last_rendered: Option<RenderKey>,
    pub(crate) backdrop_buffer: Option<MemoryRenderBuffer>,
    pub(crate) backdrop_size: Option<(i32, i32)>,
}

pub(crate) struct AltTabEntry {
    pub(crate) window: Window,
    pub(crate) app_name: String,
    pub(crate) icon_pixbuf: Option<Pixbuf>,
}

pub(crate) struct AltTabSwitcher {
    pub(crate) entries: Vec<AltTabEntry>,
    pub(crate) selected_index: usize,
    pub(crate) hovered: Option<usize>,
    pub(crate) animation: SwitcherMotion,
    pub(crate) closing: bool,
    pub(crate) last_step: Option<Instant>,
    pub(crate) held_direction: Option<i32>,
    pub(crate) repeat_started: Option<Instant>,
    pub(crate) last_repeat: Option<Instant>,
    pub(crate) scroll_direction: f64,
}

impl AltTabSwitcher {
    pub(crate) fn visual_selection(&self) -> f64 {
        self.animation.scroll()
    }

    pub(crate) fn stage_progress(&self) -> f64 {
        self.animation.stage()
    }

    pub(crate) fn restart_stage(&mut self) {
        self.animation.restart_stage();
    }

    pub(crate) fn presence(&self) -> f64 {
        self.animation.presence()
    }

    pub(crate) fn set_hover(&mut self, index: Option<usize>) {
        if self.hovered != index {
            self.hovered = index;
            if let Some(index) = index {
                self.animation
                    .retarget_highlight_at(index as f64, HOVER_DURATION, Instant::now());
            }
        }
    }

    pub(crate) fn highlight_position(&self) -> f64 {
        self.animation.highlight()
    }

    pub(crate) fn tab_pressed(&mut self, direction: i32) -> bool {
        if self.closing || self.held_direction == Some(direction) {
            return false;
        }
        self.held_direction = Some(direction);
        let now = Instant::now();
        self.repeat_started = Some(now);
        self.last_repeat = Some(now);
        true
    }

    pub(crate) fn tab_released(&mut self, direction: i32) {
        if self.held_direction == Some(direction) {
            self.stop_key_repeat();
        }
    }

    fn stop_key_repeat(&mut self) {
        self.held_direction = None;
        self.repeat_started = None;
        self.last_repeat = None;
    }

    pub(crate) fn tick_key_repeat(&mut self) {
        if self.closing {
            return;
        }
        let Some(direction) = self.held_direction else {
            return;
        };
        let Some(started) = self.repeat_started else {
            return;
        };
        let now = Instant::now();
        let delay = Duration::from_millis(common::constants::KEY_REPEAT_DELAY_MS);
        let interval = Duration::from_millis(common::constants::KEY_REPEAT_INTERVAL_MS);
        if now.duration_since(started) >= delay
            && now.duration_since(self.last_repeat.unwrap_or(started)) >= interval
        {
            self.last_repeat = Some(now);
            self.repeat_step(direction);
        }
    }

    fn repeat_step(&mut self, direction: i32) {
        let count = self.entries.len();
        if count < 2 {
            return;
        }
        let (target, wrapped) =
            step_target(self.animation.scroll_target(), f64::from(direction), count);
        self.selected_index = target.round() as usize;
        let duration = Duration::from_millis(common::constants::KEY_REPEAT_INTERVAL_MS);
        let now = Instant::now();
        if wrapped {
            self.animation.snap_positions_at(target, now);
        } else {
            self.animation
                .retarget_positions_at(target, duration, Easing::Linear, now);
        }
        self.last_step = Some(Instant::now());
    }

    pub(crate) fn begin_close(&mut self) {
        if self.closing {
            return;
        }
        self.closing = true;
        self.hovered = None;
        self.stop_key_repeat();
        self.animation.close();
    }

    pub(crate) fn drag_by(&mut self, slots: f64) {
        let count = self.entries.len();
        if count < 2 || self.closing {
            return;
        }
        self.hovered = None;
        let current = self.animation.scroll_target();
        let (next, _) = step_target(current, slots, count);
        self.selected_index = next.round() as usize;
        self.animation.snap_positions_at(next, Instant::now());
    }

    pub(crate) fn finish_drag(&mut self) {
        let count = self.entries.len();
        if count < 2 || self.closing {
            return;
        }
        let nearest = self.animation.scroll().round().rem_euclid(count as f64);
        self.selected_index = nearest as usize;
        self.animation.retarget_positions_at(
            nearest,
            SWITCHER_SCROLL_DURATION,
            Easing::EaseOutCubic,
            Instant::now(),
        );
        self.restart_stage();
    }
}

pub(crate) fn step_target(current: f64, direction: f64, count: usize) -> (f64, bool) {
    let raw = current + direction;
    let n = count as f64;
    if raw >= n {
        (0.0, true)
    } else if raw < 0.0 {
        (n - 1.0, true)
    } else {
        (raw, false)
    }
}
