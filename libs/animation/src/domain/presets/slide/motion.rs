use crate::domain::{AnimationSpec, SlotId};
use common::enums::Easing;
use common::GpuProperty;
use common::SlideDirection;
use std::time::Duration;

pub fn slide_in(direction: SlideDirection, distance: i32, duration: Duration) -> AnimationSpec {
    slide_in_after(direction, distance, Duration::ZERO, duration)
}

pub fn slide_in_after(
    direction: SlideDirection,
    distance: i32,
    delay: Duration,
    duration: Duration,
) -> AnimationSpec {
    let (offset_x, offset_y) = direction.offset(distance);
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Opacity, 0.0)
        .set(GpuProperty::TranslateX, offset_x)
        .set(GpuProperty::TranslateY, offset_y)
        .animate_after(
            GpuProperty::Opacity,
            1.0,
            delay,
            duration,
            Easing::EaseOutCubic,
        )
        .animate_after(
            GpuProperty::TranslateX,
            0.0,
            delay,
            duration,
            Easing::EaseOutCubic,
        )
        .animate_after(
            GpuProperty::TranslateY,
            0.0,
            delay,
            duration,
            Easing::EaseOutCubic,
        );
    spec
}

pub fn slide_out(
    direction: SlideDirection,
    distance: i32,
    from_opacity: f64,
    duration: Duration,
) -> AnimationSpec {
    let (offset_x, offset_y) = direction.offset(distance);
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Opacity, from_opacity)
        .animate(GpuProperty::Opacity, 0.0, duration, Easing::EaseOutCubic)
        .animate(
            GpuProperty::TranslateX,
            offset_x,
            duration,
            Easing::EaseOutCubic,
        )
        .animate(
            GpuProperty::TranslateY,
            offset_y,
            duration,
            Easing::EaseOutCubic,
        );
    spec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delayed_slide_holds_the_start_pose_until_the_delay_elapses() {
        let now = std::time::Instant::now();
        let delay = Duration::from_millis(120);
        let duration = Duration::from_millis(180);
        let spec = slide_in_after(SlideDirection::Down, 10, delay, duration);
        let animator = spec.animator_at(SlotId::MAIN, now).expect("main layer");

        assert_eq!(spec.duration(), delay + duration);
        assert_eq!(animator.frame_at(now).opacity, 0.0);
        assert_eq!(animator.frame_at(now + delay / 2).opacity, 0.0);
        assert!((animator.frame_at(now + delay + duration).opacity - 1.0).abs() < 1e-6);
        assert!(!animator.is_animating_at(now + delay + duration));
    }
}
