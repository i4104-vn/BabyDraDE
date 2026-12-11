use crate::application::ports::{AnimationTarget, RenderEngine, RenderId, RenderTick};
use crate::domain::{GpuAnimator, GpuFrame};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

pub struct FakeRenderEngine {
    entries: Vec<(RenderId, GpuAnimator)>,
    next_id: u64,
    live: Rc<RefCell<Vec<RenderId>>>,
}

impl Clone for FakeRenderEngine {
    fn clone(&self) -> Self {
        Self {
            entries: Vec::new(),
            next_id: self.next_id,
            live: Rc::clone(&self.live),
        }
    }
}

impl Default for FakeRenderEngine {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl FakeRenderEngine {
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 1,
            live: Rc::default(),
        }
    }

    #[must_use]
    pub fn live_ids(&self) -> Vec<RenderId> {
        self.live.borrow().clone()
    }
}

impl RenderEngine for FakeRenderEngine {
    fn insert(&mut self, animator: GpuAnimator) -> RenderId {
        let id = RenderId::new(self.next_id);
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.entries.push((id, animator));
        self.live.borrow_mut().push(id);
        id
    }

    fn remove(&mut self, id: RenderId) -> Option<GpuAnimator> {
        let index = self
            .entries
            .iter()
            .position(|(current, _)| *current == id)?;
        self.live.borrow_mut().retain(|current| *current != id);
        Some(self.entries.swap_remove(index).1)
    }

    fn get(&self, id: RenderId) -> Option<&GpuAnimator> {
        self.entries
            .iter()
            .find(|(current, _)| *current == id)
            .map(|(_, animator)| animator)
    }

    fn advance(&mut self, now: Instant) -> RenderTick {
        let mut active = false;
        let mut frames = Vec::new();
        for (id, animator) in &self.entries {
            if animator.is_animating_at(now) {
                frames.push((*id, animator.frame_at(now)));
                active = true;
            }
        }
        RenderTick { active, frames }
    }

    fn is_animating_at(&self, now: Instant) -> bool {
        self.entries
            .iter()
            .any(|(_, animator)| animator.is_animating_at(now))
    }
}

#[derive(Clone)]
pub struct FakeTarget {
    alive: Rc<Cell<bool>>,
    frames: Rc<RefCell<Vec<GpuFrame>>>,
}

impl Default for FakeTarget {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl FakeTarget {
    #[must_use]
    pub fn new() -> Self {
        Self {
            alive: Rc::new(Cell::new(true)),
            frames: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn set_alive(&self, alive: bool) {
        self.alive.set(alive);
    }

    #[must_use]
    pub fn present_count(&self) -> usize {
        self.frames.borrow().len()
    }

    #[must_use]
    pub fn frames(&self) -> Vec<GpuFrame> {
        self.frames.borrow().clone()
    }
}

impl AnimationTarget for FakeTarget {
    fn present(&mut self, frame: &GpuFrame) {
        self.frames.borrow_mut().push(*frame);
    }

    fn is_alive(&self) -> bool {
        self.alive.get()
    }
}
