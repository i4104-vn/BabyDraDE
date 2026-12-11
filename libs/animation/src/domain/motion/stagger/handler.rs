use crate::domain::motion::Tween;
use common::enums::Easing;
use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub struct Stagger {
    pub(super) clock: Tween,
    lead_span: f64,
    start: f64,
    span: f64,
    step: f64,
}

impl Stagger {
    pub fn new(lead_span: f64, start: f64, span: f64, step: f64) -> Self {
        Self {
            clock: Tween::settled(0.0),
            lead_span: lead_span.max(f64::EPSILON),
            start,
            span: span.max(f64::EPSILON),
            step,
        }
    }

    #[inline]
    pub fn reveal(&mut self, duration: Duration) {
        if self.clock.target() != 1.0 {
            self.clock.retarget(1.0, duration, Easing::Linear);
        }
    }

    #[inline]
    pub fn dismiss(&mut self, duration: Duration) {
        if self.clock.target() != 0.0 {
            self.clock.retarget(0.0, duration, Easing::Linear);
        }
    }

    #[inline]
    pub fn snap_to(&mut self, value: f64) {
        self.clock.snap_to(value);
    }

    #[inline]
    pub fn progress(&self, index: usize) -> f64 {
        self.progress_at(index, std::time::Instant::now())
    }

    #[inline]
    pub fn progress_at(&self, index: usize, now: std::time::Instant) -> f64 {
        let t = self.clock.value_at(now).clamp(0.0, 1.0);
        let (delay, span) = if index == 0 {
            (0.0, self.lead_span)
        } else {
            (self.start + (index - 1) as f64 * self.step, self.span)
        };
        ((t - delay) / span).clamp(0.0, 1.0)
    }
}
