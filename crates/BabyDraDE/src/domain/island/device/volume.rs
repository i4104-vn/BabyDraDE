#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VolumeState {
    volume: f64,
    muted: bool,
}

impl VolumeState {
    pub fn new(volume: f64, muted: bool) -> Self {
        Self { volume, muted }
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
        let state = VolumeState::new(42.5, true);

        assert_eq!(state.volume(), 42.5);
        assert!(state.muted());
    }
}
