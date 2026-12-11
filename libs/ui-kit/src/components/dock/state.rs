use super::DockSide;
use animation::{DockMotion, GpuFrame};
use common::constants::{launcher::PANEL_WIDTH, KEY_REPEAT_DELAY_MS, KEY_REPEAT_INTERVAL_MS};
use common::{Easing, FADE_IN_DURATION, FADE_OUT_DURATION, HOVER_DURATION, SCROLL_DURATION};
use std::time::{Duration, Instant};

fn step_target(current: f64, delta: f64, count: usize) -> (f64, bool) {
    let raw = current + delta;
    let n = count as f64;
    if raw >= n {
        (0.0, true)
    } else if raw < 0.0 {
        (n - 1.0, true)
    } else {
        (raw, false)
    }
}

pub struct DockState {
    pub animation: DockMotion,
    pub selected: Option<usize>,
    pub hovered: Option<usize>,
    pub closing: bool,
    held_direction: Option<i32>,
    repeat_started: Option<Instant>,
    last_repeat: Option<Instant>,
}

impl Default for DockState {
    fn default() -> Self {
        Self::new()
    }
}

impl DockState {
    pub fn new() -> Self {
        Self {
            animation: DockMotion::new(),
            selected: None,
            hovered: None,
            closing: false,
            held_direction: None,
            repeat_started: None,
            last_repeat: None,
        }
    }

    pub fn position(&self) -> f64 {
        self.animation.position()
    }

    pub fn presence(&self) -> f64 {
        self.animation.presence()
    }

    pub fn display_position(&self) -> f64 {
        self.animation.highlight()
    }

    pub fn display_selected(&self) -> Option<usize> {
        self.hovered.or(self.selected)
    }

    pub fn set_hover(&mut self, index: usize) {
        if self.hovered != Some(index) {
            self.hovered = Some(index);
            self.animation
                .animate_highlight(index as f64, HOVER_DURATION, Easing::EaseOutCubic);
        }
    }

    pub fn clear_hover(&mut self) {
        if self.hovered.take().is_some() {
            self.animation.animate_highlight(
                self.animation.position_target(),
                HOVER_DURATION,
                Easing::EaseOutCubic,
            );
        }
    }

    pub fn is_closing(&self) -> bool {
        self.closing
    }

    pub fn open(&mut self, index: usize, animate: bool) {
        self.closing = false;
        self.hovered = None;
        self.selected = Some(index);
        self.animation.snap_selection(index as f64);
        if animate {
            self.animation
                .animate_presence(1.0, FADE_IN_DURATION, Easing::EaseOutCubic);
        } else {
            self.animation.snap_presence(1.0);
        }
    }

    pub fn begin_close(&mut self) {
        if self.closing {
            return;
        }
        self.closing = true;
        self.hovered = None;
        self.stop_key_repeat();
        self.animation
            .animate_presence(0.0, FADE_OUT_DURATION, Easing::EaseOutCubic);
    }

    pub fn finish_close(&mut self) {
        self.closing = false;
        self.hovered = None;
        self.selected = None;
        self.animation.snap_selection(0.0);
        self.animation.snap_presence(0.0);
    }

    pub fn slide_offset(&self, side: DockSide) -> f64 {
        self.slide_offset_at(side, Instant::now())
    }

    pub fn slide_offset_at(&self, side: DockSide, now: Instant) -> f64 {
        let presence = self.animation_frame_at(now).opacity;
        let offset = (1.0 - presence.clamp(0.0, 1.0)) * PANEL_WIDTH;
        match side {
            DockSide::Left => -offset,
            DockSide::Right => offset,
        }
    }

    pub fn move_selection(&mut self, count: usize, delta: i32, duration: Duration) {
        if count == 0 || self.closing {
            return;
        }
        self.hovered = None;
        let (next, wrapped) = step_target(self.animation.position_target(), delta as f64, count);
        self.selected = Some(next as usize);
        if wrapped {
            self.animation.snap_selection(next);
        } else {
            self.animation
                .animate_selection(next, duration, Easing::EaseOutCubic);
        }
    }

    pub fn select(&mut self, index: usize, duration: Duration) {
        self.hovered = None;
        self.selected = Some(index);
        self.animation
            .animate_selection(index as f64, duration, Easing::EaseOutCubic);
    }

    pub fn repeat_move(&mut self, count: usize, direction: i32) {
        if count == 0 || self.closing {
            return;
        }
        self.hovered = None;
        let (next, wrapped) =
            step_target(self.animation.position_target(), direction as f64, count);
        self.selected = Some(next as usize);
        if wrapped {
            self.animation.snap_selection(next);
        } else {
            let duration = Duration::from_millis(KEY_REPEAT_INTERVAL_MS);
            self.animation
                .animate_selection(next, duration, Easing::Linear);
        }
    }

    pub fn scroll_by(&mut self, count: usize, slots: f64) {
        if count == 0 || self.closing {
            return;
        }
        self.hovered = None;
        let delta = if slots.abs() < 1.0 {
            slots.signum()
        } else {
            slots.round()
        };
        let (next, wrapped) = step_target(self.animation.position_target(), delta, count);
        self.selected = Some(next as usize);
        if wrapped {
            self.animation.snap_selection(next);
        } else {
            self.animation
                .animate_selection(next, SCROLL_DURATION, Easing::EaseOutCubic);
        }
    }

    pub fn drag_by(&mut self, count: usize, delta: f64) {
        if count == 0 || self.closing {
            return;
        }
        self.hovered = None;
        let current = self.animation.position_target();
        let (next, _) = step_target(current, delta, count);
        self.selected = Some(next.round() as usize);
        self.animation.snap_selection(next);
    }

    pub fn finish_drag(&mut self, count: usize) {
        if count == 0 || self.closing {
            return;
        }
        let nearest = self.animation.position().round().rem_euclid(count as f64);
        self.selected = Some(nearest as usize);
        self.animation
            .animate_selection(nearest, SCROLL_DURATION, Easing::EaseOutCubic);
    }

    pub fn key_pressed(&mut self, direction: i32) -> bool {
        if self.closing || self.held_direction == Some(direction) {
            return false;
        }
        self.held_direction = Some(direction);
        let now = Instant::now();
        self.repeat_started = Some(now);
        self.last_repeat = Some(now);
        true
    }

    pub fn key_released(&mut self, direction: i32) {
        if self.held_direction == Some(direction) {
            self.stop_key_repeat();
        }
    }

    pub fn stop_key_repeat(&mut self) {
        self.held_direction = None;
        self.repeat_started = None;
        self.last_repeat = None;
    }

    pub fn tick_key_repeat(&mut self, count: usize) {
        let Some(direction) = self.held_direction else {
            return;
        };
        let Some(started) = self.repeat_started else {
            return;
        };
        let now = Instant::now();
        if now.duration_since(started) >= Duration::from_millis(KEY_REPEAT_DELAY_MS)
            && now.duration_since(self.last_repeat.unwrap_or(started))
                >= Duration::from_millis(KEY_REPEAT_INTERVAL_MS)
        {
            self.last_repeat = Some(now);
            self.repeat_move(count, direction);
        }
    }

    pub fn animation_tick(&self) -> u64 {
        self.animation.cache_tick()
    }

    pub fn animation_frame_at(&self, now: Instant) -> GpuFrame {
        self.animation.frame_at(now)
    }
}
