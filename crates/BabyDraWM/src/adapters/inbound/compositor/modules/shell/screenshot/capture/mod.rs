mod implementation;
mod render;
mod transform;

pub(crate) use implementation::{take_requested, trigger};
pub(crate) use render::capture_screen;
