use common::enums::MuteState;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VolumeState {
    volume: f64,
    muted: bool,
}

impl VolumeState {
    pub fn new(volume: f64, mute_state: MuteState) -> Self {
        let clamped = if volume.is_finite() {
            volume.clamp(0.0, 150.0)
        } else {
            0.0
        };
        Self {
            volume: clamped,
            muted: matches!(mute_state, MuteState::Muted),
        }
    }

    pub fn volume(&self) -> f64 {
        self.volume
    }

    pub fn muted(&self) -> bool {
        self.muted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_exposes_its_reading() {
        let state = VolumeState::new(42.5, MuteState::Muted);

        assert_eq!(state.volume(), 42.5);
        assert!(state.muted());
    }

    #[test]
    fn state_clamps_out_of_range_and_non_finite_volumes() {
        assert_eq!(VolumeState::new(-10.0, MuteState::Unmuted).volume(), 0.0);
        assert_eq!(VolumeState::new(250.0, MuteState::Unmuted).volume(), 150.0);
        assert_eq!(VolumeState::new(f64::NAN, MuteState::Unmuted).volume(), 0.0);
    }
}
