pub mod adapters;
pub mod application;
pub mod domain;
pub mod presets;

pub use adapters::gpu::GpuRenderEngine;
#[cfg(feature = "gtk")]
pub use adapters::gtk;
pub use application::{
    AnimationHandle, AnimationRouter, AnimationTarget, PlayOptions, RenderEngine, RenderId,
    RenderTick, SourceBinding, TargetBinding,
};
pub use domain::easing::EasingExt;
pub use domain::motion::{Spring, Stagger, Tween};
pub use domain::{
    AnimationSource, AnimationSpec, Cancel, GpuAnimator, GpuFrame, GpuTransform, LayerSpec, SlotId,
    TrackInstruction,
};
pub use presets::*;
