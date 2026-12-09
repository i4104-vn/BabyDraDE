use crate::domain::motion::Tween;
use common::constants::visual::animation::{
    ANIMATION_SETTLED_TICK as SETTLED_TICK, FRAME_INTERVAL,
};
use std::time::Instant;

pub(crate) fn frame_index_since(started_at: Instant) -> u64 {
    let elapsed = started_at.elapsed();
    (elapsed.as_nanos() / FRAME_INTERVAL.as_nanos()) as u64
}

#[inline]
pub(crate) fn tick_between(started_at: Instant, now: Instant) -> u64 {
    now.saturating_duration_since(started_at)
        .as_micros()
        .min(u64::MAX as u128) as u64
}

impl Tween {
    #[inline]
    pub fn cache_tick(&self) -> u64 {
        if self.is_animating() {
            self.frame_tick()
        } else {
            SETTLED_TICK
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::enums::Easing;
    use std::time::Duration;

    #[test]
    fn tick_between_is_consistent() {
        let started = Instant::now();
        let later = started + Duration::from_micros(500);
        assert_eq!(tick_between(started, later), 500);
    }

    #[test]
    fn frame_index_is_quantized_to_the_target_frame_rate() {
        let started = Instant::now() - FRAME_INTERVAL * 3 + Duration::from_micros(1);
        assert_eq!(frame_index_since(started), 2);
    }

    #[test]
    fn a_single_settled_tween_reports_the_sentinel() {
        let tween = Tween::settled(1.0);
        assert_eq!(tween.cache_tick(), SETTLED_TICK);
    }

    #[test]
    fn animating_tween_overrides_the_sentinel() {
        let moving = Tween::new(0.0, 1.0, Duration::from_secs(10), Easing::Linear);
        assert!(moving.cache_tick() < SETTLED_TICK);
    }
}
