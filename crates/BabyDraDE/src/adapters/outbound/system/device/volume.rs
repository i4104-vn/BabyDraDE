use crate::domain::island::VolumeState;

pub fn state() -> VolumeState {
    let (volume, muted) = services::system::volume::get_volume_state();
    VolumeState::new(volume, muted)
}
