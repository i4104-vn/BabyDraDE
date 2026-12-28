mod implementation;
mod render;
mod save;
mod state;
mod transform;

pub(crate) use implementation::{take_requested, trigger};
pub(crate) use render::capture_screen;
pub(crate) use state::CaptureState;
