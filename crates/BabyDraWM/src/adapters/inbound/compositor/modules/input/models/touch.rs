use common::TouchEdge;
use smithay::utils::{Logical, Point};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub(crate) struct TouchSlotData {
    pub(crate) start: Point<f64, Logical>,
    pub(crate) current: Point<f64, Logical>,
    pub(crate) start_time_ms: u64,
    pub(crate) edge: Option<TouchEdge>,
    pub(crate) max_pull: f64,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct TouchGestureBuffer {
    pub(crate) slots: HashMap<smithay::backend::input::TouchSlot, TouchSlotData>,
    pub(crate) consumed: bool,
    pub(crate) scrubbing: bool,
    pub(crate) scrub_start_x: f64,
    pub(crate) scrub_base_index: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct OverlayTouchState {
    pub(crate) slot: smithay::backend::input::TouchSlot,
    pub(crate) start_pos: Point<f64, Logical>,
    pub(crate) last_pos: Point<f64, Logical>,
    pub(crate) has_dragged: bool,
    pub(crate) is_switcher: bool,
}
