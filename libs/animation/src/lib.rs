//! Frame-rate independent animation primitives shared by BabyDraDE UI and compositor.
//!
//! The reusable GPU-only animation engine lives in [`engine`]. It intentionally
//! exposes only compositor-level channels (opacity, affine transform, corner
//! radius, and blur radius). Every frame it produces is consumed by a GPU
//! renderer: GTK's GSK renderer for shell widgets, and Smithay's Glow renderer
//! for the compositor. Layout properties such as width, height, margins, and size
//! requests are not representable by the engine, which prevents CPU
//! relayout-driven animation from entering the render path.

pub mod curves;
pub mod engine;
#[cfg(feature = "gtk")]
pub mod gtk;
pub mod spring;
pub mod stagger;
pub mod tick;
pub mod time;
pub mod tween;
pub use curves::Easing;
#[cfg(feature = "gtk")]
pub use engine::gtk as gtk_gpu;
#[cfg(feature = "gtk")]
pub use engine::GtkGpuTarget;
pub use engine::{
    GpuAnimationEngine, GpuAnimationId, GpuAnimationSink, GpuAnimator, GpuFrame, GpuProperty,
    GpuTick, GpuTransform,
};
pub use spring::{Spring, SpringConfig};
pub use stagger::Stagger;
pub use tick::{animation_tick, SETTLED_TICK};
pub use time::{
    bounded_delta, frame_index_since, tick_between, tick_since, DEFAULT_DURATION,
    DOCK_TARGET_ANIM_DURATION, FADE_IN_DURATION, FADE_OUT_DURATION, FRAME_INTERVAL, HOVER_DURATION,
    NAVIGATION_DURATION, REVEAL_DURATION, SCROLL_DURATION, SEARCH_REVEAL_DURATION,
    STAGE_ANIM_DURATION, SWITCHER_PREVIEW_DURATION, SWITCHER_SCROLL_DURATION, TARGET_FPS,
    WINDOW_CLOSE_DURATION, WINDOW_GEOMETRY_DURATION, WINDOW_MINIMIZE_DURATION,
    WINDOW_OPEN_DURATION, WINDOW_RESTORE_DURATION,
};
pub use tween::Tween;
