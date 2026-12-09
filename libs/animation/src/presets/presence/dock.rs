use crate::domain::{AnimationSource, AnimationSpec, GpuAnimator, GpuFrame, SlotId};
use common::enums::Easing;
use common::GpuProperty;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct DockMotion {
    animator: GpuAnimator,
}

impl Default for DockMotion {
    fn default() -> Self {
        Self::new()
    }
}

impl DockMotion {
    pub fn new() -> Self {
        Self::new_at(Instant::now())
    }

    pub fn new_at(now: Instant) -> Self {
        let mut spec = AnimationSpec::new();
        spec.layer(SlotId::MAIN).set(GpuProperty::Opacity, 0.0);
        Self {
            animator: spec
                .animator_at(SlotId::MAIN, now)
                .expect("dock layer exists"),
        }
    }

    pub fn position(&self) -> f64 {
        self.animator.value(GpuProperty::TranslateX)
    }

    pub fn position_target(&self) -> f64 {
        self.animator.target(GpuProperty::TranslateX)
    }

    pub fn highlight(&self) -> f64 {
        self.animator.value(GpuProperty::TranslateY)
    }

    pub fn presence(&self) -> f64 {
        self.animator.value(GpuProperty::Opacity)
    }

    pub fn presence_animating(&self) -> bool {
        self.animator
            .is_property_animating_at(GpuProperty::Opacity, Instant::now())
    }

    pub fn cache_tick(&self) -> u64 {
        self.animator.cache_tick()
    }

    pub fn snap_selection(&mut self, position: f64) {
        let now = Instant::now();
        self.snap_selection_at(position, now);
    }

    pub fn snap_selection_at(&mut self, position: f64, now: Instant) {
        self.animator.set_at(GpuProperty::TranslateX, position, now);
        self.animator.set_at(GpuProperty::TranslateY, position, now);
    }

    pub fn animate_selection(&mut self, position: f64, duration: Duration, easing: Easing) {
        let now = Instant::now();
        self.animate_selection_at(position, duration, easing, now);
    }

    pub fn animate_selection_at(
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
    }

    pub fn animate_highlight(&mut self, position: f64, duration: Duration, easing: Easing) {
        self.animator
            .animate(GpuProperty::TranslateY, position, duration, easing);
    }

    pub fn snap_presence(&mut self, presence: f64) {
        self.animator.set(GpuProperty::Opacity, presence);
    }

    pub fn animate_presence(&mut self, presence: f64, duration: Duration, easing: Easing) {
        self.animator
            .animate(GpuProperty::Opacity, presence, duration, easing);
    }

    pub fn animator(&self) -> GpuAnimator {
        self.animator
    }

    pub fn frame_at(&self, now: Instant) -> GpuFrame {
        self.animator.frame_at(now)
    }
}

impl AnimationSource for DockMotion {
    fn frame_at(&self, now: Instant) -> GpuFrame {
        self.animator.frame_at(now)
    }

    fn is_animating_at(&self, now: Instant) -> bool {
        self.animator.is_animating_at(now)
    }
}
