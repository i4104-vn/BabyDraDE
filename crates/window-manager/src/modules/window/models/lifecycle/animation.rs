use animation::Tween;
use smithay::utils::{Logical, Rectangle};

#[derive(Debug, Clone, Copy)]
pub(crate) struct GeometryTransition {
    pub(crate) from: Rectangle<f64, Logical>,
    pub(crate) to: Rectangle<f64, Logical>,
}

#[derive(Debug, Clone)]
pub(crate) enum WindowAnimation {
    Opening(Tween),
    Closing(Tween),
    Minimizing(Tween),
    Restoring(Tween),
    Transition {
        tween: Tween,
        geometry: GeometryTransition,
    },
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
