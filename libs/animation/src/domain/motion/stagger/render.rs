use super::handler::Stagger;
use crate::domain::motion::Tween;

impl Stagger {
    #[inline]
    pub fn value(&self) -> f64 {
        self.clock.value()
    }

    #[inline]
    pub fn value_at(&self, now: std::time::Instant) -> f64 {
        self.clock.value_at(now)
    }

    #[inline]
    pub fn target(&self) -> f64 {
        self.clock.target()
    }

    #[inline]
    pub fn is_animating(&self) -> bool {
        self.clock.is_animating()
    }

    #[inline]
    pub fn is_animating_at(&self, now: std::time::Instant) -> bool {
        self.clock.is_animating_at(now)
    }

    #[inline]
    pub fn tween(&self) -> &Tween {
        &self.clock
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn elements_reveal_in_order() {
        let mut sequence = Stagger::new(0.2, 0.2, 0.2, 0.1);
        sequence.reveal(Duration::from_millis(20));
        let base = std::time::Instant::now();
        let p0 = sequence.progress_at(0, base);
        let p1 = sequence.progress_at(1, base);
        let p2 = sequence.progress_at(2, base);
        assert!(p0 >= p1);
        assert!(p1 >= p2);
        let lead = sequence.progress_at(0, base + Duration::from_millis(20));
        assert_eq!(lead, 1.0);
    }

    #[test]
    fn resting_sequence_reports_zero_progress() {
        let sequence = Stagger::new(0.2, 0.2, 0.2, 0.1);
        assert_eq!(sequence.progress(0), 0.0);
        assert_eq!(sequence.progress(3), 0.0);
    }

    #[test]
    fn snap_to_settles_without_animating() {
        let mut sequence = Stagger::new(0.2, 0.2, 0.2, 0.1);
        sequence.reveal(Duration::from_secs(1));
        sequence.snap_to(1.0);
        assert!(!sequence.is_animating());
        assert_eq!(sequence.progress(0), 1.0);
    }
}
