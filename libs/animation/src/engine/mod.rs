//! Reusable GPU-only animation engine.
//!
//! The engine intentionally exposes only compositor-level channels (opacity,
//! affine transform, corner radius, and blur radius). Every frame it produces is
//! consumed by a GPU renderer: GTK's GSK renderer for shell widgets, and
//! Smithay's Glow renderer for the compositor. Layout properties such as width,
//! height, margins, and size requests are not representable by the engine, which
//! prevents CPU relayout-driven animation from entering the render path.
//!
//! - [`GpuAnimator`] animates the channels of one element.
//! - [`GpuAnimationEngine`] schedules any number of animators.
//! - [`GpuAnimationSink`] is the GPU presentation contract.
//! - `GtkGpuTarget` adapts a GTK widget through GSK, when the `gtk` feature is
//!   enabled.

mod animator;
mod frame;
mod property;
mod scheduler;

#[cfg(feature = "gtk")]
pub mod gtk;

pub use animator::GpuAnimator;
pub use frame::{GpuFrame, GpuTransform};
#[cfg(feature = "gtk")]
pub use gtk::GtkGpuTarget;
pub use property::GpuProperty;
pub use scheduler::{GpuAnimationEngine, GpuAnimationId, GpuAnimationSink, GpuTick};
