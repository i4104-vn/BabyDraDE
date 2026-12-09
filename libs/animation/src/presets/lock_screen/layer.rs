use crate::domain::{AnimationSource, AnimationSpec, GpuAnimator, GpuFrame, SlotId};
use common::constants::lock::{LOCK_FADE_IN_DURATION, LOCK_FADE_OUT_DURATION};
use common::constants::visual::animation::{LOCK_LAYER_ENTER_SCALE, LOCK_LAYER_EXIT_SCALE};
use common::enums::Easing;
use common::GpuProperty;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerLockFrame {
    pub alpha: f32,
    pub scale: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct LayerLockMotion {
    animator: GpuAnimator,
}

impl LayerLockMotion {
    pub fn entering() -> Self {
        Self::entering_at(Instant::now())
    }

    pub fn entering_at(now: Instant) -> Self {
        Self::from_spec_at(enter_spec(), now)
    }

    pub fn exiting_from(alpha: f32, scale: f64) -> Self {
        Self::exiting_from_at(alpha, scale, Instant::now())
    }

    pub fn exiting_from_at(alpha: f32, scale: f64, now: Instant) -> Self {
        Self::from_spec_at(exit_spec(alpha, scale), now)
    }

    pub fn frame(&self) -> LayerLockFrame {
        self.frame_at(Instant::now())
    }

    pub fn frame_at(&self, now: Instant) -> LayerLockFrame {
        let frame = self.animator.frame_at(now);
        LayerLockFrame {
            alpha: frame.opacity as f32,
            scale: frame.transform.scale_x,
        }
    }

    pub fn is_animating(&self) -> bool {
        self.is_animating_at(Instant::now())
    }

    pub fn is_animating_at(&self, now: Instant) -> bool {
        self.animator.is_animating_at(now)
    }

    fn from_spec_at(spec: AnimationSpec, now: Instant) -> Self {
        Self {
            animator: spec
                .animator_at(SlotId::MAIN, now)
                .expect("layer lock layer exists"),
        }
    }
}

impl AnimationSource for LayerLockMotion {
    fn frame_at(&self, now: Instant) -> GpuFrame {
        self.animator.frame_at(now)
    }

    fn is_animating_at(&self, now: Instant) -> bool {
        self.animator.is_animating_at(now)
    }
}

#[must_use]
pub fn enter_spec() -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Opacity, 0.0)
        .set(GpuProperty::ScaleX, LOCK_LAYER_ENTER_SCALE)
        .set(GpuProperty::ScaleY, LOCK_LAYER_ENTER_SCALE)
        .animate(
            GpuProperty::Opacity,
            1.0,
            LOCK_FADE_IN_DURATION,
            Easing::EaseOutQuart,
        )
        .animate(
            GpuProperty::ScaleX,
            1.0,
            LOCK_FADE_IN_DURATION,
            Easing::EaseOutQuart,
        )
        .animate(
            GpuProperty::ScaleY,
            1.0,
            LOCK_FADE_IN_DURATION,
            Easing::EaseOutQuart,
        );
    spec
}

#[must_use]
pub fn exit_spec(alpha: f32, scale: f64) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Opacity, alpha as f64)
        .set(GpuProperty::ScaleX, scale)
        .set(GpuProperty::ScaleY, scale)
        .animate(
            GpuProperty::Opacity,
            0.0,
            LOCK_FADE_OUT_DURATION,
            Easing::EaseInOutCubic,
        )
        .animate(
            GpuProperty::ScaleX,
            LOCK_LAYER_EXIT_SCALE,
            LOCK_FADE_OUT_DURATION,
            Easing::EaseInOutCubic,
        )
        .animate(
            GpuProperty::ScaleY,
            LOCK_LAYER_EXIT_SCALE,
            LOCK_FADE_OUT_DURATION,
            Easing::EaseInOutCubic,
        );
    spec
}
