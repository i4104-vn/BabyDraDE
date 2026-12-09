use crate::domain::frame::{GpuFrame, GpuTransform};
use crate::domain::motion::{Spring, Tween};
use crate::domain::time::tick_between;
use common::constants::visual::animation::ANIMATION_SETTLED_TICK as SETTLED_TICK;
use common::enums::Easing;
use common::GpuProperty;
use common::SpringConfig;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
enum Track {
    Tween(Tween),
    Spring(Spring),
}

impl Track {
    fn settled_at(value: f64, now: Instant) -> Self {
        Self::Tween(Tween::settled_at(value, now))
    }

    fn value_at(self, now: Instant) -> f64 {
        match self {
            Self::Tween(tween) => tween.value_at(now),
            Self::Spring(spring) => spring.value_at(now),
        }
    }

    fn target(self) -> f64 {
        match self {
            Self::Tween(tween) => tween.target(),
            Self::Spring(spring) => spring.target(),
        }
    }

    fn is_animating_at(self, now: Instant) -> bool {
        match self {
            Self::Tween(tween) => tween.is_animating_at(now),
            Self::Spring(spring) => spring.is_animating_at(now),
        }
    }

    fn snap_to_at(&mut self, value: f64, now: Instant) {
        *self = Self::settled_at(value, now);
    }

    fn retarget_tween_at(
        &mut self,
        to: f64,
        delay: Duration,
        duration: Duration,
        easing: Easing,
        now: Instant,
    ) {
        let from = self.value_at(now);
        let started_at = start_after(now, delay);
        *self = if from == to {
            Self::Tween(Tween::settled_at(to, started_at))
        } else {
            Self::Tween(Tween::new_at(from, to, duration, easing, started_at))
        };
    }

    fn retarget_spring_at(&mut self, to: f64, delay: Duration, config: SpringConfig, now: Instant) {
        let from = self.value_at(now);
        let velocity = match self {
            Self::Tween(_) => 0.0,
            Self::Spring(spring) => spring.velocity_at(now),
        };
        let started_at = start_after(now, delay);
        *self = Self::Spring(Spring::new_with_velocity_at(
            from, to, velocity, config, started_at,
        ));
    }
}

fn start_after(now: Instant, delay: Duration) -> Instant {
    now.checked_add(delay).unwrap_or(now)
}

#[derive(Clone, Copy, Debug)]
#[must_use = "the animator must be stored or driven"]
pub struct GpuAnimator {
    tracks: [Track; GpuProperty::ALL.len()],
    baseline: Instant,
    revision: u64,
}

impl Default for GpuAnimator {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl GpuAnimator {
    #[inline]
    pub fn new() -> Self {
        Self::new_at(Instant::now())
    }

    pub fn new_at(now: Instant) -> Self {
        Self {
            tracks: std::array::from_fn(|index| {
                Track::settled_at(GpuProperty::ALL[index].default_value(), now)
            }),
            baseline: now,
            revision: 0,
        }
    }

    #[inline]
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    #[inline]
    #[must_use]
    pub fn value(&self, property: GpuProperty) -> f64 {
        self.value_at(property, Instant::now())
    }

    #[inline]
    #[must_use]
    pub fn value_at(&self, property: GpuProperty, now: Instant) -> f64 {
        self.tracks[property.index()].value_at(now)
    }

    #[inline]
    #[must_use]
    pub fn target(&self, property: GpuProperty) -> f64 {
        self.tracks[property.index()].target()
    }

    #[inline]
    pub fn set(&mut self, property: GpuProperty, value: f64) {
        self.set_at(property, value, Instant::now());
    }

    pub fn set_at(&mut self, property: GpuProperty, value: f64, now: Instant) {
        self.tracks[property.index()].snap_to_at(value, now);
        self.bump_revision();
    }

    #[inline]
    pub fn animate(&mut self, property: GpuProperty, to: f64, duration: Duration, easing: Easing) {
        self.animate_at(property, to, duration, easing, Instant::now());
    }

    pub fn animate_at(
        &mut self,
        property: GpuProperty,
        to: f64,
        duration: Duration,
        easing: Easing,
        now: Instant,
    ) {
        self.animate_after_at(property, to, Duration::ZERO, duration, easing, now);
    }

    #[inline]
    pub fn animate_after(
        &mut self,
        property: GpuProperty,
        to: f64,
        delay: Duration,
        duration: Duration,
        easing: Easing,
    ) {
        self.animate_after_at(property, to, delay, duration, easing, Instant::now());
    }

    pub fn animate_after_at(
        &mut self,
        property: GpuProperty,
        to: f64,
        delay: Duration,
        duration: Duration,
        easing: Easing,
        now: Instant,
    ) {
        self.tracks[property.index()].retarget_tween_at(to, delay, duration, easing, now);
        self.bump_revision();
    }

    #[inline]
    pub fn spring(&mut self, property: GpuProperty, to: f64, config: SpringConfig) {
        self.spring_at(property, to, config, Instant::now());
    }

    pub fn spring_at(
        &mut self,
        property: GpuProperty,
        to: f64,
        config: SpringConfig,
        now: Instant,
    ) {
        self.spring_after_at(property, to, Duration::ZERO, config, now);
    }

    #[inline]
    pub fn spring_after(
        &mut self,
        property: GpuProperty,
        to: f64,
        delay: Duration,
        config: SpringConfig,
    ) {
        self.spring_after_at(property, to, delay, config, Instant::now());
    }

    pub fn spring_after_at(
        &mut self,
        property: GpuProperty,
        to: f64,
        delay: Duration,
        config: SpringConfig,
        now: Instant,
    ) {
        self.tracks[property.index()].retarget_spring_at(to, delay, config, now);
        self.bump_revision();
    }

    #[inline]
    pub fn settle(&mut self) {
        self.settle_at(Instant::now());
    }

    pub fn settle_at(&mut self, now: Instant) {
        let mut changed = false;
        for track in &mut self.tracks {
            if track.is_animating_at(now) {
                track.snap_to_at(track.target(), now);
                changed = true;
            }
        }
        if changed {
            self.bump_revision();
        }
    }

    #[inline]
    #[must_use]
    pub fn is_animating(&self) -> bool {
        self.is_animating_at(Instant::now())
    }

    #[must_use]
    pub fn is_animating_at(&self, now: Instant) -> bool {
        self.tracks.iter().any(|track| track.is_animating_at(now))
    }

    #[must_use]
    pub fn is_property_animating_at(&self, property: GpuProperty, now: Instant) -> bool {
        self.tracks[property.index()].is_animating_at(now)
    }

    #[inline]
    pub fn transform(&self) -> GpuTransform {
        self.transform_at(Instant::now())
    }

    pub fn transform_at(&self, now: Instant) -> GpuTransform {
        GpuTransform {
            translate_x: self.value_at(GpuProperty::TranslateX, now),
            translate_y: self.value_at(GpuProperty::TranslateY, now),
            scale_x: self.value_at(GpuProperty::ScaleX, now),
            scale_y: self.value_at(GpuProperty::ScaleY, now),
            rotation: self.value_at(GpuProperty::Rotation, now),
        }
    }

    #[inline]
    pub fn frame(&self) -> GpuFrame {
        self.frame_at(Instant::now())
    }

    pub fn frame_at(&self, now: Instant) -> GpuFrame {
        GpuFrame {
            opacity: clamp_unit(self.value_at(GpuProperty::Opacity, now)),
            transform: self.transform_at(now),
            corner_radius: non_negative(self.value_at(GpuProperty::CornerRadius, now)),
            blur_radius: non_negative(self.value_at(GpuProperty::BlurRadius, now)),
            revision: self.revision,
        }
    }

    #[inline]
    #[must_use]
    pub fn cache_tick(&self) -> u64 {
        self.cache_tick_at(Instant::now())
    }

    #[must_use]
    pub fn cache_tick_at(&self, now: Instant) -> u64 {
        if self.is_animating_at(now) {
            tick_between(self.baseline, now)
        } else {
            SETTLED_TICK
        }
    }

    #[inline]
    fn bump_revision(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}

#[inline]
fn clamp_unit(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

#[inline]
fn non_negative(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn every_channel_has_a_stable_render_slot() {
        for (slot, property) in GpuProperty::ALL.into_iter().enumerate() {
            assert_eq!(property.index(), slot);
        }
    }

    #[test]
    fn default_values_match_the_render_identity() {
        assert_eq!(GpuProperty::Opacity.default_value(), 1.0);
        assert_eq!(GpuProperty::ScaleX.default_value(), 1.0);
        assert_eq!(GpuProperty::ScaleY.default_value(), 1.0);
        assert_eq!(GpuProperty::TranslateX.default_value(), 0.0);
        assert_eq!(GpuProperty::Rotation.default_value(), 0.0);
        assert_eq!(GpuProperty::CornerRadius.default_value(), 0.0);
        assert_eq!(GpuProperty::BlurRadius.default_value(), 0.0);
    }

    #[test]
    fn a_new_animator_is_identity_and_settled() {
        let animator = GpuAnimator::default();

        assert_eq!(animator.frame(), GpuFrame::identity());
        assert!(!animator.is_animating());
        assert_eq!(animator.cache_tick(), SETTLED_TICK);
    }

    #[test]
    fn tween_samples_render_state_without_touching_layout() {
        let start = Instant::now();
        let mut animator = GpuAnimator::new_at(start);
        animator.set_at(GpuProperty::Opacity, 0.0, start);
        animator.set_at(GpuProperty::ScaleX, 0.5, start);
        animator.set_at(GpuProperty::ScaleY, 0.5, start);

        animator.animate_at(
            GpuProperty::Opacity,
            1.0,
            Duration::from_millis(1000),
            Easing::Linear,
            start,
        );
        animator.animate_at(
            GpuProperty::ScaleX,
            1.5,
            Duration::from_millis(1000),
            Easing::Linear,
            start,
        );
        animator.animate_at(
            GpuProperty::ScaleY,
            1.5,
            Duration::from_millis(1000),
            Easing::Linear,
            start,
        );

        assert_eq!(animator.value_at(GpuProperty::Opacity, start), 0.0);
        assert_eq!(animator.value_at(GpuProperty::Opacity, at(start, 500)), 0.5);
        assert_eq!(animator.value_at(GpuProperty::ScaleX, at(start, 500)), 1.0);
        assert!(animator.is_animating_at(at(start, 999)));

        let final_frame = animator.frame_at(at(start, 1000));
        assert_eq!(final_frame.opacity, 1.0);
        assert_eq!(final_frame.transform.scale_x, 1.5);
        assert_eq!(final_frame.transform.scale_y, 1.5);
        assert!(!animator.is_animating_at(at(start, 1000)));
    }

    #[test]
    fn delayed_animation_holds_its_start_value() {
        let start = Instant::now();
        let mut animator = GpuAnimator::new_at(start);
        animator.set_at(GpuProperty::TranslateX, 0.0, start);
        animator.animate_after_at(
            GpuProperty::TranslateX,
            100.0,
            Duration::from_millis(100),
            Duration::from_millis(400),
            Easing::Linear,
            start,
        );

        assert_eq!(
            animator.value_at(GpuProperty::TranslateX, at(start, 50)),
            0.0
        );
        assert_eq!(
            animator.value_at(GpuProperty::TranslateX, at(start, 300)),
            50.0
        );
        assert_eq!(
            animator.value_at(GpuProperty::TranslateX, at(start, 500)),
            100.0
        );
    }

    #[test]
    fn retarget_preserves_the_current_visual_value() {
        let start = Instant::now();
        let mut animator = GpuAnimator::new_at(start);
        animator.set_at(GpuProperty::TranslateY, 0.0, start);
        animator.animate_at(
            GpuProperty::TranslateY,
            100.0,
            Duration::from_millis(1000),
            Easing::Linear,
            start,
        );

        let middle = at(start, 500);
        assert_eq!(animator.value_at(GpuProperty::TranslateY, middle), 50.0);

        animator.animate_at(
            GpuProperty::TranslateY,
            0.0,
            Duration::from_millis(1000),
            Easing::Linear,
            middle,
        );
        assert_eq!(animator.value_at(GpuProperty::TranslateY, middle), 50.0);
        assert_eq!(
            animator.value_at(GpuProperty::TranslateY, at(start, 1000)),
            25.0
        );
    }

    #[test]
    fn spring_retarget_keeps_momentum() {
        let start = Instant::now();
        let mut animator = GpuAnimator::new_at(start);
        animator.set_at(GpuProperty::TranslateX, 0.0, start);
        animator.spring_at(GpuProperty::TranslateX, 100.0, SpringConfig::SMOOTH, start);

        let middle = at(start, 120);
        let before = animator.value_at(GpuProperty::TranslateX, middle);
        assert!(before > 0.0);

        animator.spring_at(GpuProperty::TranslateX, 0.0, SpringConfig::SMOOTH, middle);
        assert_eq!(animator.value_at(GpuProperty::TranslateX, middle), before);
        assert!(animator.is_animating_at(middle));
    }

    #[test]
    fn frames_clamp_opacity_and_render_radii() {
        let mut animator = GpuAnimator::default();
        animator.set(GpuProperty::Opacity, 2.0);
        animator.set(GpuProperty::CornerRadius, -4.0);
        animator.set(GpuProperty::BlurRadius, -1.0);

        let frame = animator.frame();
        assert_eq!(frame.opacity, 1.0);
        assert_eq!(frame.corner_radius, 0.0);
        assert_eq!(frame.blur_radius, 0.0);
    }

    #[test]
    fn settle_finishes_every_channel_at_its_target() {
        let start = Instant::now();
        let mut animator = GpuAnimator::new_at(start);
        animator.animate_at(
            GpuProperty::Rotation,
            90.0,
            Duration::from_secs(10),
            Easing::EaseInOutCubic,
            start,
        );
        assert!(animator.is_animating_at(start));

        animator.settle_at(at(start, 10));
        assert!(!animator.is_animating_at(at(start, 10)));
        assert_eq!(
            animator.value_at(GpuProperty::Rotation, at(start, 10)),
            90.0
        );
    }
}
