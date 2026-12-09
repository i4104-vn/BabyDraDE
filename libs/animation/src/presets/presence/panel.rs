use crate::domain::{AnimationSource, AnimationSpec, GpuAnimator, GpuFrame, SlotId};
use common::enums::Easing;
use common::GpuProperty;
use common::SWITCHER_PREVIEW_DURATION;
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
pub struct PanelMotion {
    animator: GpuAnimator,
}

impl PanelMotion {
    pub fn opening() -> Self {
        Self::opening_at(Instant::now())
    }

    pub fn opening_at(now: Instant) -> Self {
        Self::opening_from_at(0.0, now)
    }

    pub fn opening_from(offset_x: f64) -> Self {
        Self::opening_from_at(offset_x, Instant::now())
    }

    pub fn opening_from_at(offset_x: f64, now: Instant) -> Self {
        let mut spec = AnimationSpec::new();
        spec.layer(SlotId::MAIN)
            .set(GpuProperty::Opacity, 0.0)
            .set(GpuProperty::TranslateX, offset_x)
            .animate(
                GpuProperty::Opacity,
                1.0,
                SWITCHER_PREVIEW_DURATION,
                Easing::EaseOutCubic,
            )
            .animate(
                GpuProperty::TranslateX,
                0.0,
                SWITCHER_PREVIEW_DURATION,
                Easing::EaseOutCubic,
            );
        Self {
            animator: spec
                .animator_at(SlotId::MAIN, now)
                .expect("panel layer exists"),
        }
    }

    pub fn close_at(&mut self, now: Instant) {
        self.close_to_at(self.animator.value_at(GpuProperty::TranslateX, now), now);
    }

    pub fn close_to_at(&mut self, offset_x: f64, now: Instant) {
        self.animator.animate_at(
            GpuProperty::Opacity,
            0.0,
            SWITCHER_PREVIEW_DURATION,
            Easing::EaseInOutCubic,
            now,
        );
        self.animator.animate_at(
            GpuProperty::TranslateX,
            offset_x,
            SWITCHER_PREVIEW_DURATION,
            Easing::EaseInOutCubic,
            now,
        );
    }

    pub fn opacity_at(&self, now: Instant) -> f64 {
        self.animator.value_at(GpuProperty::Opacity, now)
    }

    pub fn animator(&self) -> GpuAnimator {
        self.animator
    }
}

impl AnimationSource for PanelMotion {
    fn frame_at(&self, now: Instant) -> GpuFrame {
        self.animator.frame_at(now)
    }

    fn is_animating_at(&self, now: Instant) -> bool {
        self.animator.is_animating_at(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_opens_from_transparent_and_closes_to_transparent() {
        let now = Instant::now();
        let mut motion = PanelMotion::opening_at(now);
        assert_eq!(motion.opacity_at(now), 0.0);
        let opened = now + SWITCHER_PREVIEW_DURATION;
        assert!((motion.opacity_at(opened) - 1.0).abs() < 1e-6);
        motion.close_at(opened);
        assert!((motion.opacity_at(opened) - 1.0).abs() < 1e-6);
        assert!((motion.opacity_at(opened + SWITCHER_PREVIEW_DURATION)).abs() < 1e-6);
    }
}
