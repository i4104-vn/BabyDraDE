pub mod adapters;
pub mod application;
pub mod domain;

/// @deprecated Use `animation::GpuRenderEngine` instead.
pub use adapters::gpu::GpuRenderEngine;

#[cfg(feature = "gtk")]
pub use adapters::gtk;

pub use application::{
    AnimationHandle, AnimationRouter, AnimationTarget, PlayOptions, RenderEngine, RenderId,
    RenderTick, SourceBinding, TargetBinding,
};
pub use domain::easing::EasingExt;
pub use domain::motion::{Spring, Stagger, Tween};
pub use domain::presets::{
    fade, fade_after, fade_layer, layer_lock_enter_spec, layer_lock_exit_spec, lock_art_spin_spec,
    lock_black_enter_spec, lock_black_exit_spec, lock_enter_spec, lock_entry_hide_spec,
    lock_entry_reveal_spec, lock_exit_spec, lock_view_to_media_spec, lock_view_to_password_spec,
    pop, pop_after, resize_size, resize_width, resize_width_fade, resize_width_pop, shake,
    slide_in, slide_in_after, slide_out, AudioVisualizer, DockMotion, LayerLockFrame,
    LayerLockMotion, LockPose, LockScreenMotion, PanelMotion, SearchMotion, SwitcherMotion,
    WindowFrame, WindowMotion, LOCK_MEDIA_SLOT, LOCK_PASSWORD_SLOT,
};
pub use domain::{
    AnimationSource, AnimationSpec, Cancel, GpuAnimator, GpuFrame, GpuTransform, LayerSpec, SlotId,
    TrackInstruction,
};
