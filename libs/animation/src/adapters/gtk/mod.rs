mod generation;
mod layer;
mod runner;
mod runtime;
mod target;
mod visualizer;

pub use generation::{AnimationGeneration, GenerationGuard, GenerationToken};
pub use layer::GpuLayerBox;
pub use runner::{cancel, play, play_all, play_source, play_sources, sample};
pub use target::GtkGpuTarget;
pub use visualizer::{run_audio_visualizer, run_audio_visualizer_with_levels};

/// @deprecated Use `animation::PlayOptions` instead.
pub use crate::application::PlayOptions;
