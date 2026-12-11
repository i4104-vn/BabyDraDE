mod animation;
mod cancel;
mod frame;
mod property;
mod time;

pub mod easing;
pub mod motion;
pub mod presets;

pub use animation::{AnimationSource, AnimationSpec, LayerSpec, SlotId, TrackInstruction};
pub use cancel::Cancel;
pub use frame::{GpuFrame, GpuTransform};
pub use property::GpuAnimator;
pub(crate) use time::tick_between;
