use crate::domain::easing::EasingExt;
use crate::domain::{AnimationSource, GpuAnimator, GpuFrame};
use common::constants::launcher::SEARCH_ELEMENT_FLY_DISTANCE;
use common::enums::Easing;
use common::GpuProperty;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct SearchMotion {
    animator: GpuAnimator,
    lead_span: f64,
    start: f64,
    span: f64,
    step: f64,
}

impl SearchMotion {
    pub fn new(lead_span: f64, start: f64, span: f64, step: f64) -> Self {
        let now = Instant::now();
        let mut animator = GpuAnimator::new_at(now);
        animator.set_at(GpuProperty::Opacity, 0.0, now);
        Self {
            animator,
            lead_span: lead_span.max(f64::EPSILON),
            start,
            span: span.max(f64::EPSILON),
            step,
        }
    }

    pub fn reveal(&mut self, duration: Duration) {
        if self.target() != 1.0 {
            self.animator
                .animate(GpuProperty::Opacity, 1.0, duration, Easing::Linear);
        }
    }

    pub fn dismiss(&mut self, duration: Duration) {
        if self.target() != 0.0 {
            self.animator
                .animate(GpuProperty::Opacity, 0.0, duration, Easing::Linear);
        }
    }

    pub fn snap_to(&mut self, value: f64) {
        self.animator.set(GpuProperty::Opacity, value);
    }

    pub fn target(&self) -> f64 {
        self.animator.target(GpuProperty::Opacity)
    }

    pub fn value(&self) -> f64 {
        self.animator.value(GpuProperty::Opacity)
    }

    pub fn presence(&self) -> f64 {
        Easing::EaseOutCubic.apply(self.value().clamp(0.0, 1.0))
    }

    pub fn input_frame(&self) -> GpuFrame {
        self.frame_for(0, Instant::now())
    }

    pub fn row_frame(&self, element: usize) -> GpuFrame {
        self.frame_for(element + 1, Instant::now())
    }

    pub fn cache_tick(&self) -> u64 {
        self.animator.cache_tick()
    }

    fn frame_for(&self, index: usize, now: Instant) -> GpuFrame {
        let overall = self
            .animator
            .value_at(GpuProperty::Opacity, now)
            .clamp(0.0, 1.0);
        let (delay, span) = if index == 0 {
            (0.0, self.lead_span)
        } else {
            (self.start + (index - 1) as f64 * self.step, self.span)
        };
        let progress = ((overall - delay) / span).clamp(0.0, 1.0);
        let mut frame = self.animator.frame_at(now);
        frame.opacity = Easing::EaseOutCubic.apply(progress);
        frame.transform.translate_y =
            (1.0 - Easing::EaseOutBack.apply(progress)) * SEARCH_ELEMENT_FLY_DISTANCE;
        frame
    }
}

impl AnimationSource for SearchMotion {
    fn frame_at(&self, now: Instant) -> GpuFrame {
        self.frame_for(0, now)
    }

    fn is_animating_at(&self, now: Instant) -> bool {
        self.animator.is_animating_at(now)
    }
}
