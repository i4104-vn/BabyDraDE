use crate::domain::{AnimationSpec, GpuAnimator, SlotId};
use common::constants::lock::{LOCK_FADE_IN_DURATION, LOCK_FADE_OUT_DURATION};
use common::constants::visual::animation::{
    LOCK_SCREEN_ENTER_BACKDROP_ZOOM_START, LOCK_SCREEN_ENTER_CARD_DELAY_FRACTION,
    LOCK_SCREEN_ENTER_CARD_OFFSET_Y, LOCK_SCREEN_ENTER_CARD_SCALE_START,
    LOCK_SCREEN_ENTER_CARD_SPAN_FRACTION, LOCK_SCREEN_EXIT_BACKDROP_ZOOM_DELTA,
    LOCK_SCREEN_EXIT_CARD_OFFSET_Y_DELTA, LOCK_SCREEN_EXIT_CARD_SCALE_DELTA,
    LOCK_SCREEN_EXIT_CARD_SPAN_FRACTION,
};
use common::enums::Easing;
use common::GpuProperty;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LockPose {
    pub backdrop_opacity: f64,
    pub backdrop_zoom: f64,
    pub card_opacity: f64,
    pub card_scale: f64,
    pub card_offset_y: f64,
}

impl LockPose {
    #[must_use]
    pub const fn entering() -> Self {
        Self {
            backdrop_opacity: 0.0,
            backdrop_zoom: LOCK_SCREEN_ENTER_BACKDROP_ZOOM_START,
            card_opacity: 0.0,
            card_scale: LOCK_SCREEN_ENTER_CARD_SCALE_START,
            card_offset_y: LOCK_SCREEN_ENTER_CARD_OFFSET_Y,
        }
    }

    #[must_use]
    pub const fn visible() -> Self {
        Self {
            backdrop_opacity: 1.0,
            backdrop_zoom: 1.0,
            card_opacity: 1.0,
            card_scale: 1.0,
            card_offset_y: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LockScreenMotion {
    backdrop: GpuAnimator,
    card: GpuAnimator,
}

impl LockScreenMotion {
    pub fn entering() -> Self {
        Self::entering_at(Instant::now())
    }

    pub fn entering_at(now: Instant) -> Self {
        Self::from_spec_at(enter_spec(), now)
    }

    pub fn exiting_from(pose: LockPose) -> Self {
        Self::exiting_from_at(pose, Instant::now())
    }

    pub fn exiting_from_at(pose: LockPose, now: Instant) -> Self {
        Self::from_spec_at(exit_spec(pose), now)
    }

    pub fn frame(&self) -> LockPose {
        self.frame_at(Instant::now())
    }

    pub fn frame_at(&self, now: Instant) -> LockPose {
        let backdrop = self.backdrop.frame_at(now);
        let card = self.card.frame_at(now);
        LockPose {
            backdrop_opacity: backdrop.opacity,
            backdrop_zoom: backdrop.transform.scale_x,
            card_opacity: card.opacity,
            card_scale: card.transform.scale_x,
            card_offset_y: card.transform.translate_y,
        }
    }

    fn from_spec_at(spec: AnimationSpec, now: Instant) -> Self {
        let backdrop = spec
            .animator_at(SlotId::BACKDROP, now)
            .expect("backdrop layer exists");
        let card = spec
            .animator_at(SlotId::CARD, now)
            .expect("card layer exists");
        Self { backdrop, card }
    }
}

#[must_use]
pub fn enter_spec() -> AnimationSpec {
    let pose = LockPose::entering();
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::BACKDROP)
        .set(GpuProperty::Opacity, pose.backdrop_opacity)
        .set(GpuProperty::ScaleX, pose.backdrop_zoom)
        .set(GpuProperty::ScaleY, pose.backdrop_zoom)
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

    let delay = scaled(LOCK_FADE_IN_DURATION, LOCK_SCREEN_ENTER_CARD_DELAY_FRACTION);
    let span = scaled(LOCK_FADE_IN_DURATION, LOCK_SCREEN_ENTER_CARD_SPAN_FRACTION);
    spec.layer(SlotId::CARD)
        .set(GpuProperty::Opacity, pose.card_opacity)
        .set(GpuProperty::ScaleX, pose.card_scale)
        .set(GpuProperty::ScaleY, pose.card_scale)
        .set(GpuProperty::TranslateY, pose.card_offset_y)
        .animate_after(GpuProperty::Opacity, 1.0, delay, span, Easing::EaseOutCubic)
        .animate_after(GpuProperty::ScaleX, 1.0, delay, span, Easing::EaseOutCubic)
        .animate_after(GpuProperty::ScaleY, 1.0, delay, span, Easing::EaseOutCubic)
        .animate_after(
            GpuProperty::TranslateY,
            0.0,
            delay,
            span,
            Easing::EaseOutCubic,
        );
    spec
}

#[must_use]
pub fn exit_spec(pose: LockPose) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    let zoom_target = pose.backdrop_zoom + LOCK_SCREEN_EXIT_BACKDROP_ZOOM_DELTA;
    spec.layer(SlotId::BACKDROP)
        .set(GpuProperty::Opacity, pose.backdrop_opacity)
        .set(GpuProperty::ScaleX, pose.backdrop_zoom)
        .set(GpuProperty::ScaleY, pose.backdrop_zoom)
        .animate(
            GpuProperty::Opacity,
            0.0,
            LOCK_FADE_OUT_DURATION,
            Easing::EaseInOutCubic,
        )
        .animate(
            GpuProperty::ScaleX,
            zoom_target,
            LOCK_FADE_OUT_DURATION,
            Easing::EaseInOutCubic,
        )
        .animate(
            GpuProperty::ScaleY,
            zoom_target,
            LOCK_FADE_OUT_DURATION,
            Easing::EaseInOutCubic,
        );

    let span = scaled(LOCK_FADE_OUT_DURATION, LOCK_SCREEN_EXIT_CARD_SPAN_FRACTION);
    spec.layer(SlotId::CARD)
        .set(GpuProperty::Opacity, pose.card_opacity)
        .set(GpuProperty::ScaleX, pose.card_scale)
        .set(GpuProperty::ScaleY, pose.card_scale)
        .set(GpuProperty::TranslateY, pose.card_offset_y)
        .animate(GpuProperty::Opacity, 0.0, span, Easing::EaseInCubic)
        .animate(
            GpuProperty::ScaleX,
            pose.card_scale - LOCK_SCREEN_EXIT_CARD_SCALE_DELTA,
            span,
            Easing::EaseInCubic,
        )
        .animate(
            GpuProperty::ScaleY,
            pose.card_scale - LOCK_SCREEN_EXIT_CARD_SCALE_DELTA,
            span,
            Easing::EaseInCubic,
        )
        .animate(
            GpuProperty::TranslateY,
            pose.card_offset_y + LOCK_SCREEN_EXIT_CARD_OFFSET_Y_DELTA,
            span,
            Easing::EaseInCubic,
        );
    spec
}

fn scaled(duration: Duration, fraction: f64) -> Duration {
    duration.mul_f64(fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entrance_starts_at_the_entering_pose() {
        let now = Instant::now();
        let frame = LockScreenMotion::entering_at(now).frame_at(now);
        assert_eq!(frame, LockPose::entering());
    }

    #[test]
    fn entrance_settles_to_identity() {
        let now = Instant::now();
        let frame = LockScreenMotion::entering_at(now).frame_at(now + LOCK_FADE_IN_DURATION);
        assert!((frame.backdrop_opacity - 1.0).abs() < 1e-6);
        assert!((frame.backdrop_zoom - 1.0).abs() < 1e-6);
        assert!((frame.card_opacity - 1.0).abs() < 1e-6);
        assert!((frame.card_scale - 1.0).abs() < 1e-6);
        assert!(frame.card_offset_y.abs() < 1e-6);
    }
}
