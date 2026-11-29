use common::SpringConfig;
use std::time::Instant;

use super::solver::solve_spring;

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub(super) started_at: Instant,
    pub(super) from: f64,
    pub(super) to: f64,
    initial_velocity: f64,
    pub(super) config: SpringConfig,
    settle_threshold: f64,
    settle_velocity_threshold: f64,
}

impl Default for Spring {
    #[inline]
    fn default() -> Self {
        Self::settled(0.0)
    }
}

impl Spring {
    #[inline]
    pub fn new(from: f64, to: f64, config: SpringConfig) -> Self {
        Self::new_with_velocity_at(from, to, 0.0, config, Instant::now())
    }

    #[inline]
    pub fn new_with_velocity(
        from: f64,
        to: f64,
        initial_velocity: f64,
        config: SpringConfig,
    ) -> Self {
        Self::new_with_velocity_at(from, to, initial_velocity, config, Instant::now())
    }

    #[inline]
    pub fn new_with_velocity_at(
        from: f64,
        to: f64,
        initial_velocity: f64,
        config: SpringConfig,
        started_at: Instant,
    ) -> Self {
        let config = SpringConfig::new(config.stiffness, config.damping, config.mass);
        Self {
            started_at,
            from,
            to,
            initial_velocity,
            config,
            settle_threshold: 0.001,
            settle_velocity_threshold: 0.01,
        }
    }

    #[inline]
    pub fn settled(value: f64) -> Self {
        Self::settled_at(value, Instant::now())
    }

    #[inline]
    pub fn settled_at(value: f64, started_at: Instant) -> Self {
        Self {
            started_at,
            from: value,
            to: value,
            initial_velocity: 0.0,
            config: SpringConfig::default(),
            settle_threshold: 0.001,
            settle_velocity_threshold: 0.01,
        }
    }

    #[inline]
    pub fn with_settle_threshold(
        mut self,
        position_threshold: f64,
        velocity_threshold: f64,
    ) -> Self {
        self.settle_threshold = position_threshold.max(1e-6);
        self.settle_velocity_threshold = velocity_threshold.max(1e-6);
        self
    }

    #[inline]
    pub fn retarget(&mut self, to: f64) {
        self.retarget_at(to, Instant::now());
    }

    /// Restarts from the current value and velocity toward a new target at a given instant.
    #[inline]
    pub fn retarget_at(&mut self, to: f64, now: Instant) {
        let current_value = self.value_at(now);
        let current_velocity = self.velocity_at(now);

        if (current_value - to).abs() <= self.settle_threshold
            && current_velocity.abs() <= self.settle_velocity_threshold
        {
            *self = Self::settled_at(to, now);
        } else {
            *self =
                Self::new_with_velocity_at(current_value, to, current_velocity, self.config, now);
        }
    }

    #[inline]
    pub fn snap_to(&mut self, value: f64) {
        *self = Self::settled(value);
    }

    pub(crate) fn solve_at(&self, now: Instant) -> (f64, f64, bool) {
        let elapsed = now.saturating_duration_since(self.started_at).as_secs_f64();
        let y0 = self.from - self.to;
        let v0 = self.initial_velocity;

        if y0.abs() <= self.settle_threshold && v0.abs() <= self.settle_velocity_threshold {
            return (self.to, 0.0, true);
        }

        if elapsed <= 0.0 {
            return (self.from, v0, false);
        }

        let (y, v) = solve_spring(&self.config, y0, v0, elapsed);

        let is_settled =
            y.abs() <= self.settle_threshold && v.abs() <= self.settle_velocity_threshold;
        if is_settled {
            (self.to, 0.0, true)
        } else {
            (self.to + y, v, false)
        }
    }
}
