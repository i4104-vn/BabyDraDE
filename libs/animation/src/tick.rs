use crate::tween::Tween;

pub const SETTLED_TICK: u64 = u64::MAX;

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

/// Returns the latest frame tick among animating tweens, or `SETTLED_TICK` when all are idle.
#[inline]
pub fn animation_tick<'a>(tweens: impl IntoIterator<Item = &'a Tween>) -> u64 {
    tweens
        .into_iter()
        .filter(|tween| tween.is_animating())
        .map(|tween| tween.frame_tick())
        .max()
        .unwrap_or(SETTLED_TICK)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Easing;
    use std::time::Duration;

    #[test]
    fn a_single_settled_tween_reports_the_sentinel() {
        let tween = Tween::settled(1.0);
        assert_eq!(tween.cache_tick(), SETTLED_TICK);
        assert_eq!(animation_tick([&tween]), SETTLED_TICK);
    }

    #[test]
    fn animating_tweens_override_the_sentinel() {
        let moving = Tween::new(0.0, 1.0, Duration::from_secs(10), Easing::Linear);
        let resting = Tween::settled(1.0);
        let tick = animation_tick([&resting, &moving]);
        assert!(tick < SETTLED_TICK);
        assert!(moving.cache_tick() < SETTLED_TICK);
    }
}
