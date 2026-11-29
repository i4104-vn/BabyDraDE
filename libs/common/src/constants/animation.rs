
use std::time::Duration;

pub const TARGET_FPS: u32 = 120;

pub const FRAME_INTERVAL: Duration = Duration::from_nanos(1_000_000_000 / TARGET_FPS as u64);

pub const DEFAULT_DURATION: Duration = Duration::from_millis(420);

pub const NAVIGATION_DURATION: Duration = Duration::from_millis(200);

pub const HOVER_DURATION: Duration = Duration::from_millis(140);

pub const SCROLL_DURATION: Duration = Duration::from_millis(260);

pub const FADE_IN_DURATION: Duration = Duration::from_millis(320);

pub const FADE_OUT_DURATION: Duration = Duration::from_millis(260);

pub const REVEAL_DURATION: Duration = Duration::from_millis(900);

pub const WINDOW_OPEN_DURATION: Duration = Duration::from_millis(280);
pub const WINDOW_CLOSE_DURATION: Duration = Duration::from_millis(260);
pub const WINDOW_MINIMIZE_DURATION: Duration = Duration::from_millis(280);
pub const WINDOW_RESTORE_DURATION: Duration = Duration::from_millis(300);
pub const WINDOW_GEOMETRY_DURATION: Duration = Duration::from_millis(340);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringConfig {
    pub stiffness: f64,
    pub damping: f64,
    pub mass: f64,
}

impl Default for SpringConfig {
    #[inline]
    fn default() -> Self {
        Self::SMOOTH
    }
}

impl SpringConfig {
    pub const SMOOTH: Self = Self {
        stiffness: 170.0,
        damping: 26.0,
        mass: 1.0,
    };

    pub const BOUNCY: Self = Self {
        stiffness: 180.0,
        damping: 12.0,
        mass: 1.0,
    };

    pub const SNAPPY: Self = Self {
        stiffness: 320.0,
        damping: 28.0,
        mass: 1.0,
    };

    pub const GENTLE: Self = Self {
        stiffness: 120.0,
        damping: 15.0,
        mass: 1.0,
    };

    pub const WOBBLY: Self = Self {
        stiffness: 260.0,
        damping: 10.0,
        mass: 1.0,
    };

    pub fn new(stiffness: f64, damping: f64, mass: f64) -> Self {
        Self {
            stiffness: stiffness.max(0.01),
            damping: damping.max(0.0),
            mass: mass.max(0.001),
        }
    }

    pub fn from_damping_ratio(damping_ratio: f64, frequency_hz: f64) -> Self {
        let mass = 1.0;
        let omega0 = 2.0 * std::f64::consts::PI * frequency_hz.max(0.01);
        let stiffness = mass * omega0 * omega0;
        let damping = 2.0 * damping_ratio.max(0.0) * (stiffness * mass).sqrt();
        Self {
            stiffness,
            damping,
            mass,
        }
    }

    #[inline]
    pub fn natural_frequency(&self) -> f64 {
        (self.stiffness / self.mass).sqrt()
    }

    #[inline]
    pub fn damping_ratio(&self) -> f64 {
        self.damping / (2.0 * (self.stiffness * self.mass).sqrt())
    }
}

pub const SEARCH_REVEAL_DURATION: Duration = Duration::from_millis(900);

pub const STAGE_ANIM_DURATION: Duration = Duration::from_millis(500);
pub const DOCK_TARGET_ANIM_DURATION: Duration = Duration::from_millis(420);
pub const SWITCHER_PREVIEW_DURATION: Duration = Duration::from_millis(180);
pub const SWITCHER_SCROLL_DURATION: Duration = Duration::from_millis(160);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_interval_matches_the_frame_budget() {
        assert!(FRAME_INTERVAL >= Duration::from_micros(8_333));
        assert!(FRAME_INTERVAL <= Duration::from_micros(8_334));
        assert!(DEFAULT_DURATION >= Duration::from_millis(100));
    }

    #[test]
    fn damping_ratio_presets_match_their_intent() {
        assert!((SpringConfig::SMOOTH.damping_ratio() - 1.0).abs() < 0.01);
        assert!(SpringConfig::BOUNCY.damping_ratio() < 0.5);
        assert!(SpringConfig::GENTLE.damping_ratio() > SpringConfig::BOUNCY.damping_ratio());
    }

    #[test]
    fn spring_config_clamps_non_physical_inputs() {
        let config = SpringConfig::new(-1.0, -2.0, 0.0);
        assert_eq!(config.stiffness, 0.01);
        assert_eq!(config.damping, 0.0);
        assert_eq!(config.mass, 0.001);

        let derived = SpringConfig::from_damping_ratio(0.7, 2.0);
        assert!((derived.damping_ratio() - 0.7).abs() < 1e-9);
        assert!((derived.natural_frequency() - 2.0 * std::f64::consts::PI * 2.0).abs() < 1e-9);
    }
}
