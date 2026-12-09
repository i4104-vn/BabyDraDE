use crate::domain::{AnimationSpec, SlotId};
use common::enums::Easing;
use common::GpuProperty;
use std::time::Duration;

pub fn fade(from: f64, to: f64, duration: Duration, easing: Easing) -> AnimationSpec {
    fade_after(from, to, Duration::ZERO, duration, easing)
}

pub fn fade_after(
    from: f64,
    to: f64,
    delay: Duration,
    duration: Duration,
    easing: Easing,
) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    fade_layer(&mut spec, SlotId::MAIN, from, to, delay, duration, easing);
    spec
}

pub fn fade_layer(
    spec: &mut AnimationSpec,
    slot: SlotId,
    from: f64,
    to: f64,
    delay: Duration,
    duration: Duration,
    easing: Easing,
) {
    spec.layer(slot)
        .set(GpuProperty::Opacity, from)
        .animate_after(GpuProperty::Opacity, to, delay, duration, easing);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_runs_from_zero_to_one() {
        let now = std::time::Instant::now();
        let duration = Duration::from_millis(200);
        let spec = fade(0.0, 1.0, duration, Easing::Linear);
        let animator = spec.animator_at(SlotId::MAIN, now).expect("main layer");

        assert_eq!(animator.frame_at(now).opacity, 0.0);
        assert!((animator.frame_at(now + duration).opacity - 1.0).abs() < 1e-6);
        assert!(!animator.is_animating_at(now + duration));
    }
}
