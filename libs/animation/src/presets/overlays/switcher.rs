use crate::domain::{AnimationSource, GpuAnimator, GpuFrame};
use common::enums::Easing;
use common::GpuProperty;
use common::SWITCHER_PREVIEW_DURATION;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct SwitcherMotion {
    animator: GpuAnimator,
    started_at: Instant,
}

impl SwitcherMotion {
    pub fn new_at(position: f64, now: Instant) -> Self {
        let mut animator = GpuAnimator::new_at(now);
        animator.set_at(GpuProperty::TranslateX, position, now);
        animator.set_at(GpuProperty::TranslateY, position, now);
        Self {
            animator,
            started_at: now,
        }
    }

    pub fn preview_at(position: f64, now: Instant) -> Self {
        let mut effect = Self::new_at(position, now);
        effect.animator.set_at(GpuProperty::ScaleX, 0.0, now);
        effect.animator.set_at(GpuProperty::Opacity, 0.0, now);
        effect.animator.animate_at(
            GpuProperty::ScaleX,
            1.0,
            SWITCHER_PREVIEW_DURATION,
            Easing::EaseOutCubic,
            now,
        );
        effect.animator.animate_at(
            GpuProperty::Opacity,
            1.0,
            SWITCHER_PREVIEW_DURATION,
            Easing::EaseOutCubic,
            now,
        );
        effect
    }

    pub fn scroll(&self) -> f64 {
        self.animator.value(GpuProperty::TranslateX)
    }

    pub fn scroll_target(&self) -> f64 {
        self.animator.target(GpuProperty::TranslateX)
    }

    pub fn highlight(&self) -> f64 {
        self.animator.value(GpuProperty::TranslateY)
    }

    pub fn stage(&self) -> f64 {
        self.animator.value(GpuProperty::ScaleX)
    }

    pub fn presence(&self) -> f64 {
        self.animator.value(GpuProperty::Opacity)
    }

    pub fn cache_tick(&self) -> u64 {
        self.animator.cache_tick()
    }

    pub fn is_animating_at(&self, now: Instant) -> bool {
        self.animator.is_animating_at(now)
    }

    pub fn started_at(&self) -> Instant {
        self.started_at
    }

    pub fn snap_positions_at(&mut self, position: f64, now: Instant) {
        self.animator.set_at(GpuProperty::TranslateX, position, now);
        self.animator.set_at(GpuProperty::TranslateY, position, now);
        self.started_at = now;
    }

    pub fn retarget_positions_at(
        &mut self,
        position: f64,
        duration: Duration,
        easing: Easing,
        now: Instant,
    ) {
        self.animator
            .animate_at(GpuProperty::TranslateX, position, duration, easing, now);
        self.animator
            .animate_at(GpuProperty::TranslateY, position, duration, easing, now);
        self.started_at = now;
    }

    pub fn retarget_highlight_at(&mut self, position: f64, duration: Duration, now: Instant) {
        self.animator.animate_at(
            GpuProperty::TranslateY,
            position,
            duration,
            Easing::EaseOutCubic,
            now,
        );
        self.started_at = now;
    }

    pub fn restart_stage(&mut self) {
        let now = Instant::now();
        self.animator.set_at(GpuProperty::ScaleX, 0.0, now);
        self.animator.animate_at(
            GpuProperty::ScaleX,
            1.0,
            SWITCHER_PREVIEW_DURATION,
            Easing::EaseOutCubic,
            now,
        );
        self.started_at = now;
    }

    pub fn close(&mut self) {
        self.animator.animate(
            GpuProperty::Opacity,
            0.0,
            SWITCHER_PREVIEW_DURATION,
            Easing::EaseInOutCubic,
        );
        self.started_at = Instant::now();
    }

    pub fn settle_preview_at(&mut self, now: Instant) {
        self.animator.set_at(GpuProperty::ScaleX, 1.0, now);
        self.animator.set_at(GpuProperty::Opacity, 1.0, now);
        self.started_at = now;
    }

    pub fn frame(&self) -> GpuFrame {
        self.animator.frame()
    }
}

impl AnimationSource for SwitcherMotion {
    fn frame_at(&self, now: Instant) -> GpuFrame {
        self.animator.frame_at(now)
    }

    fn is_animating_at(&self, now: Instant) -> bool {
        self.animator.is_animating_at(now)
    }
}
