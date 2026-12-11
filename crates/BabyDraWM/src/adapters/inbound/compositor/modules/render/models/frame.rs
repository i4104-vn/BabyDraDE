use super::CustomRenderElements;
use crate::adapters::inbound::compositor::modules::blur::BlurEngine;
use crate::domain::window::visual::WindowVisualState;
use smithay::{
    desktop::{Space, Window},
    output::Output,
    utils::Scale,
};
use std::sync::{Arc, Mutex};

pub(crate) struct FrameContext<'a> {
    pub(crate) output: &'a Output,
    pub(crate) scale: Scale<f64>,
    pub(crate) cursor: Option<CustomRenderElements>,
    pub(crate) below_windows: Vec<CustomRenderElements>,
    pub(crate) above_windows: Vec<CustomRenderElements>,
    pub(crate) space: &'a Space<Window>,
    pub(crate) blur_engine: Option<&'a Arc<Mutex<BlurEngine>>>,
    pub(crate) pointer: smithay::utils::Point<f64, smithay::utils::Logical>,
    pub(crate) visuals: &'a dyn Fn(&Window) -> WindowVisualState,
}
