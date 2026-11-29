
pub use services::system::volume::get_volume_state;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeState {
    pub volume: f64,
    pub muted: bool,
}

pub fn read() -> VolumeState {
    let (volume, muted) = get_volume_state();
    VolumeState { volume, muted }
}
