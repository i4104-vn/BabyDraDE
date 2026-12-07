use super::super::engine::BlurEngine;
use smithay::backend::renderer::element::Id;
use smithay::utils::{Logical, Rectangle};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub(crate) struct BlurRenderElement {
    pub(in crate::adapters::inbound::compositor::modules::blur) id: Id,
    pub(in crate::adapters::inbound::compositor::modules::blur) area: Rectangle<i32, Logical>,
    pub(in crate::adapters::inbound::compositor::modules::blur) corner_radius: f32,
    pub(in crate::adapters::inbound::compositor::modules::blur) blur_engine: Arc<Mutex<BlurEngine>>,
}

impl BlurRenderElement {
    pub(crate) fn new(
        id: Id,
        area: Rectangle<i32, Logical>,
        corner_radius: f32,
        blur_engine: Arc<Mutex<BlurEngine>>,
    ) -> Self {
        Self {
            id,
            area,
            corner_radius,
            blur_engine,
        }
    }
}
