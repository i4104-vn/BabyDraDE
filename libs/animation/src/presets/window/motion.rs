use crate::domain::{AnimationSource, AnimationSpec, GpuAnimator, GpuFrame, SlotId};
use common::constants::visual::animation::{
    WINDOW_CLOSE_DURATION, WINDOW_CLOSE_END_SCALE, WINDOW_GEOMETRY_DURATION,
    WINDOW_MINIMIZE_DURATION, WINDOW_MINIMIZE_END_SCALE, WINDOW_OPEN_DURATION,
    WINDOW_OPEN_START_SCALE, WINDOW_RESTORE_DURATION, WINDOW_RESTORE_START_SCALE,
};
use common::enums::Easing;
use common::GpuProperty;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
enum AlphaMode {
    FollowFrame,
    QuadraticFade,
    Fixed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowFrame {
    pub scale_factor: f64,
    pub alpha_factor: f32,
    pub progress: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct WindowMotion {
    animator: GpuAnimator,
    progress_inverts: bool,
    alpha: AlphaMode,
}

impl WindowMotion {
    pub fn opening() -> Self {
        Self::opening_at(Instant::now())
    }

    pub fn opening_at(now: Instant) -> Self {
        Self::from_spec_at(
            0.0,
            WINDOW_OPEN_START_SCALE,
            1.0,
            1.0,
            false,
            AlphaMode::FollowFrame,
            WINDOW_OPEN_DURATION,
            now,
        )
    }

    pub fn closing() -> Self {
        Self::closing_at(Instant::now())
    }

    pub fn closing_at(now: Instant) -> Self {
        Self::from_spec_at(
            1.0,
            1.0,
            0.0,
            WINDOW_CLOSE_END_SCALE,
            true,
            AlphaMode::QuadraticFade,
            WINDOW_CLOSE_DURATION,
            now,
        )
    }

    pub fn minimizing() -> Self {
        Self::minimizing_at(Instant::now())
    }

    pub fn minimizing_at(now: Instant) -> Self {
        Self::from_spec_at(
            1.0,
            1.0,
            0.0,
            WINDOW_MINIMIZE_END_SCALE,
            true,
            AlphaMode::QuadraticFade,
            WINDOW_MINIMIZE_DURATION,
            now,
        )
    }

    pub fn restoring() -> Self {
        Self::restoring_at(Instant::now())
    }

    pub fn restoring_at(now: Instant) -> Self {
        Self::from_spec_at(
            0.0,
            WINDOW_RESTORE_START_SCALE,
            1.0,
            1.0,
            false,
            AlphaMode::FollowFrame,
            WINDOW_RESTORE_DURATION,
            now,
        )
    }

    pub fn transition() -> Self {
        Self::transition_at(Instant::now())
    }

    pub fn transition_at(now: Instant) -> Self {
        Self::from_spec_at(
            0.0,
            1.0,
            1.0,
            1.0,
            false,
            AlphaMode::Fixed,
            WINDOW_GEOMETRY_DURATION,
            now,
        )
    }

    pub fn progress_at(&self, now: Instant) -> f64 {
        let opacity = self.animator.value_at(GpuProperty::Opacity, now);
        if self.progress_inverts {
            1.0 - opacity
        } else {
            opacity
        }
    }

    pub fn is_animating(&self) -> bool {
        self.is_animating_at(Instant::now())
    }

    pub fn is_animating_at(&self, now: Instant) -> bool {
        self.animator.is_animating_at(now)
    }

    pub fn frame(&self) -> WindowFrame {
        self.frame_at(Instant::now())
    }

    pub fn frame_at(&self, now: Instant) -> WindowFrame {
        let frame = self.animator.frame_at(now);
        let progress = self.progress_at(now).clamp(0.0, 1.0);
        let alpha_factor = match self.alpha {
            AlphaMode::FollowFrame => frame.opacity,
            AlphaMode::QuadraticFade => (1.0 - progress * progress).clamp(0.0, 1.0),
            AlphaMode::Fixed => 1.0,
        } as f32;
        WindowFrame {
            scale_factor: frame.transform.scale_x,
            alpha_factor,
            progress,
        }
    }

    pub fn animator(&self) -> GpuAnimator {
        self.animator
    }

    fn from_spec_at(
        start_opacity: f64,
        start_scale: f64,
        target_opacity: f64,
        target_scale: f64,
        progress_inverts: bool,
        alpha: AlphaMode,
        duration: Duration,
        now: Instant,
    ) -> Self {
        let mut spec = AnimationSpec::new();
        spec.layer(SlotId::MAIN)
            .set(GpuProperty::Opacity, start_opacity)
            .set(GpuProperty::ScaleX, start_scale)
            .set(GpuProperty::ScaleY, start_scale)
            .animate(
                GpuProperty::Opacity,
                target_opacity,
                duration,
                Easing::EaseInOutCubic,
            )
            .animate(
                GpuProperty::ScaleX,
                target_scale,
                duration,
                Easing::EaseInOutCubic,
            )
            .animate(
                GpuProperty::ScaleY,
                target_scale,
                duration,
                Easing::EaseInOutCubic,
            );
        Self {
            animator: spec
                .animator_at(SlotId::MAIN, now)
                .expect("window layer exists"),
            progress_inverts,
            alpha,
        }
    }
}

impl AnimationSource for WindowMotion {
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
    use common::constants::visual::animation::{
        WINDOW_CLOSE_DURATION, WINDOW_CLOSE_END_SCALE, WINDOW_GEOMETRY_DURATION,
        WINDOW_OPEN_DURATION, WINDOW_OPEN_START_SCALE,
    };

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    fn millis(duration: Duration) -> u64 {
        duration.as_millis() as u64
    }

    #[test]
    fn opening_fades_in_with_the_frame_opacity() {
        let start = Instant::now();
        let motion = WindowMotion::opening_at(start);

        let first = motion.frame_at(start);
        assert_eq!(first.progress, 0.0);
        assert_eq!(first.alpha_factor, 0.0);
        assert_eq!(first.scale_factor, WINDOW_OPEN_START_SCALE);
        assert!(motion.is_animating_at(start));

        let last = motion.frame_at(at(start, millis(WINDOW_OPEN_DURATION)));
        assert_eq!(last.progress, 1.0);
        assert_eq!(last.alpha_factor, 1.0);
        assert_eq!(last.scale_factor, 1.0);
        assert!(!motion.is_animating_at(at(start, millis(WINDOW_OPEN_DURATION))));
    }

    #[test]
    fn closing_inverts_progress_and_fades_out_quadratically() {
        let start = Instant::now();
        let motion = WindowMotion::closing_at(start);
        let middle = at(start, millis(WINDOW_CLOSE_DURATION) / 2);
        let last = at(start, millis(WINDOW_CLOSE_DURATION));

        assert_eq!(motion.progress_at(start), 0.0);
        assert_eq!(motion.frame_at(start).alpha_factor, 1.0);
        assert_eq!(motion.progress_at(last), 1.0);

        let halfway = motion.frame_at(middle);
        assert!((halfway.progress - 0.5).abs() < 1e-9);
        assert!((halfway.alpha_factor - 0.75).abs() < 1e-6);

        let finished = motion.frame_at(last);
        assert_eq!(finished.alpha_factor, 0.0);
        assert_eq!(finished.scale_factor, WINDOW_CLOSE_END_SCALE);
        assert!(!motion.is_animating_at(last));
    }

    #[test]
    fn transition_keeps_alpha_at_full_strength() {
        let start = Instant::now();
        let motion = WindowMotion::transition_at(start);
        let middle = at(start, millis(WINDOW_GEOMETRY_DURATION) / 2);

        let first = motion.frame_at(start);
        assert_eq!(first.progress, 0.0);
        assert_eq!(first.alpha_factor, 1.0);

        let halfway = motion.frame_at(middle);
        assert!((halfway.progress - 0.5).abs() < 1e-9);
        assert_eq!(halfway.alpha_factor, 1.0);
    }
}
