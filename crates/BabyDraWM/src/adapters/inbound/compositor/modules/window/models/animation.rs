use animation::{WindowFrame, WindowMotion};
use smithay::utils::{Logical, Rectangle};
use std::time::Instant;

#[derive(Debug, Clone, Copy)]
pub(crate) struct GeometryTransition {
    pub(crate) from: Rectangle<f64, Logical>,
    pub(crate) to: Rectangle<f64, Logical>,
}

#[derive(Debug, Clone)]
pub(crate) enum WindowAnimation {
    Opening(WindowMotion),
    Closing(WindowMotion),
    Minimizing(WindowMotion),
    Restoring(WindowMotion),
    Transition {
        effect: WindowMotion,
        geometry: GeometryTransition,
    },
}

impl WindowAnimation {
    pub(crate) fn is_animating(&self) -> bool {
        let now = Instant::now();
        match self {
            Self::Opening(effect)
            | Self::Closing(effect)
            | Self::Minimizing(effect)
            | Self::Restoring(effect) => effect.is_animating_at(now),
            Self::Transition { effect, .. } => effect.is_animating_at(now),
        }
    }

    pub(crate) fn frame_at(&self, now: Instant) -> WindowFrame {
        match self {
            Self::Opening(effect)
            | Self::Closing(effect)
            | Self::Minimizing(effect)
            | Self::Restoring(effect) => effect.frame_at(now),
            Self::Transition { effect, .. } => effect.frame_at(now),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct WindowAnimationRenderParams {
    pub(crate) scale_factor: f64,
    pub(crate) alpha_factor: f32,
    pub(crate) target_rect: Option<Rectangle<f64, Logical>>,
    pub(crate) base_opacity: f32,
    pub(crate) should_blur: bool,
    pub(crate) corner_radius: f32,
}
