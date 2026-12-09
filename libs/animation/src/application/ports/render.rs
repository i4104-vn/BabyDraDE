use crate::domain::{GpuAnimator, GpuFrame};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RenderId(u64);

impl RenderId {
    #[inline]
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Default)]
pub struct RenderTick {
    pub active: bool,
    pub frames: Vec<(RenderId, GpuFrame)>,
}

pub trait RenderEngine {
    fn insert(&mut self, animator: GpuAnimator) -> RenderId;

    fn remove(&mut self, id: RenderId) -> Option<GpuAnimator>;

    fn get(&self, id: RenderId) -> Option<&GpuAnimator>;

    fn advance(&mut self, now: Instant) -> RenderTick;

    fn is_animating_at(&self, now: Instant) -> bool;
}

pub trait RenderEngineMut: RenderEngine {
    fn get_mut(&mut self, id: RenderId) -> Option<&mut GpuAnimator>;
}
