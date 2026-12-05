use std::time::{Duration, Instant};

use ::animation::{Easing, Spring, SpringConfig, Tween};

const POPOVER_DURATION: Duration = Duration::from_millis(220);
const NOTICE_DURATION: Duration = Duration::from_millis(180);

#[derive(Clone, Copy, Debug)]
pub(super) struct AnimationFrame {
    pub(super) popover_opacity: f64,
    pub(super) popover_offset_y: f64,
    pub(super) popover_scale: f64,
    pub(super) notice_opacity: f64,
    pub(super) island_scale: f64,
}

pub(super) struct TopbarAnimation {
    popover: Tween,
    notice: Tween,
    island_scale: Spring,
}

impl Default for TopbarAnimation {
    fn default() -> Self {
        Self {
            popover: Tween::settled(0.0),
            notice: Tween::settled(0.0),
            island_scale: Spring::settled(1.0),
        }
    }
}

impl TopbarAnimation {
    pub(super) fn set_popover_open(&mut self, open: bool, now: Instant) {
        self.popover.retarget_at(
            if open { 1.0 } else { 0.0 },
            POPOVER_DURATION,
            if open {
                Easing::EaseOutCubic
            } else {
                Easing::EaseInCubic
            },
            now,
        );
    }

    pub(super) fn show_notice(&mut self, now: Instant) {
        self.notice
            .retarget_at(1.0, NOTICE_DURATION, Easing::EaseOutCubic, now);
    }

    pub(super) fn hide_notice(&mut self, now: Instant) {
        self.notice
            .retarget_at(0.0, NOTICE_DURATION, Easing::EaseInCubic, now);
    }

    pub(super) fn pulse_island(&mut self, now: Instant) {
        self.island_scale = Spring::new_with_velocity_at(
            self.island_scale.value_at(now),
            1.0,
            1.5,
            SpringConfig::BOUNCY,
            now,
        );
    }

    pub(super) fn sample(&self, now: Instant) -> AnimationFrame {
        let progress = self.popover.value_at(now);
        AnimationFrame {
            popover_opacity: progress,
            popover_offset_y: (1.0 - progress) * -10.0,
            popover_scale: 0.94 + progress * 0.06,
            notice_opacity: self.notice.value_at(now),
            island_scale: self.island_scale.value_at(now),
        }
    }

    pub(super) fn is_animating_at(&self, now: Instant) -> bool {
        self.popover.is_animating_at(now)
            || self.notice.is_animating_at(now)
            || self.island_scale.is_animating_at(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popover_animation_reaches_both_endpoints() {
        let start = Instant::now();
        let mut animation = TopbarAnimation::default();
        animation.set_popover_open(true, start);
        assert_eq!(animation.sample(start).popover_opacity, 0.0);
        assert_eq!(
            animation
                .sample(start + POPOVER_DURATION + Duration::from_millis(1))
                .popover_opacity,
            1.0
        );

        let close_start = start + POPOVER_DURATION + Duration::from_millis(1);
        animation.set_popover_open(false, close_start);
        assert_eq!(
            animation
                .sample(close_start + POPOVER_DURATION + Duration::from_millis(1))
                .popover_opacity,
            0.0
        );
    }
}
