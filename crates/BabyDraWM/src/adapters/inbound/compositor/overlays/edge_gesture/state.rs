use smithay::backend::renderer::element::memory::MemoryRenderBuffer;
use std::time::Instant;
use ui_kit::components::edge_gesture::{EdgeGestureSide, EdgeGestureStyle};

pub(super) type RenderKey = (i32, i32, i32, i32, EdgeGestureSide, u64, u64, u64);

#[derive(Default)]
pub(crate) struct EdgeGestureOverlay {
    pub(super) buffer: Option<MemoryRenderBuffer>,
    pub(super) region: Option<(i32, i32, i32, i32)>,
    pub(super) last_key: Option<RenderKey>,
    pub(super) style: EdgeGestureStyle,
    pub(super) active: bool,
    pub(super) smoothed_center: Option<f64>,
    pub(super) last_frame: Option<Instant>,
}

impl EdgeGestureOverlay {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(super) fn reset(&mut self) {
        self.buffer = None;
        self.region = None;
        self.last_key = None;
        self.smoothed_center = None;
        self.last_frame = None;
    }
}
