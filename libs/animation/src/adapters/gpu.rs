use crate::application::{RenderEngine, RenderEngineMut, RenderId, RenderTick};
use crate::domain::tick_between;
use crate::domain::GpuAnimator;
use common::constants::visual::animation::ANIMATION_SETTLED_TICK as SETTLED_TICK;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PresentationState {
    Pending,
    Active,
    Settled,
}

#[derive(Debug)]
struct EngineEntry {
    id: RenderId,
    animator: GpuAnimator,
    last_revision: Option<u64>,
    state: PresentationState,
}

impl EngineEntry {
    fn new(id: RenderId, animator: GpuAnimator) -> Self {
        Self {
            id,
            animator,
            last_revision: None,
            state: PresentationState::Pending,
        }
    }

    fn needs_presentation(&self, revision: u64, animating: bool) -> bool {
        self.last_revision != Some(revision) || animating || self.state == PresentationState::Active
    }

    fn record_sample(&mut self, revision: u64, animating: bool) {
        self.last_revision = Some(revision);
        self.state = if animating {
            PresentationState::Active
        } else {
            PresentationState::Settled
        };
    }
}

#[derive(Debug)]
#[must_use = "the engine must be retained while animations are running"]
pub struct GpuRenderEngine {
    started_at: Instant,
    next_id: u64,
    entries: Vec<EngineEntry>,
}

impl Default for GpuRenderEngine {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl GpuRenderEngine {
    #[inline]
    pub fn new() -> Self {
        Self::new_at(Instant::now())
    }

    pub fn new_at(now: Instant) -> Self {
        Self {
            started_at: now,
            next_id: 1,
            entries: Vec::new(),
        }
    }

    #[inline]
    pub fn tick_at(&self, now: Instant) -> u64 {
        tick_between(self.started_at, now)
    }

    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get_mut(&mut self, id: RenderId) -> Option<&mut GpuAnimator> {
        self.entries
            .iter_mut()
            .find(|entry| entry.id == id)
            .map(|entry| &mut entry.animator)
    }
}

impl RenderEngine for GpuRenderEngine {
    fn insert(&mut self, animator: GpuAnimator) -> RenderId {
        let id = RenderId::new(self.next_id);
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.entries.push(EngineEntry::new(id, animator));
        id
    }

    fn remove(&mut self, id: RenderId) -> Option<GpuAnimator> {
        let index = self.entries.iter().position(|entry| entry.id == id)?;
        Some(self.entries.swap_remove(index).animator)
    }

    fn get(&self, id: RenderId) -> Option<&GpuAnimator> {
        self.entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| &entry.animator)
    }

    fn advance(&mut self, now: Instant) -> RenderTick {
        let mut active = false;
        let mut frames = Vec::new();

        for entry in &mut self.entries {
            let animating = entry.animator.is_animating_at(now);
            let revision = entry.animator.revision();

            if entry.needs_presentation(revision, animating) {
                frames.push((entry.id, entry.animator.frame_at(now)));
            }

            entry.record_sample(revision, animating);
            active |= animating;
        }

        RenderTick { active, frames }
    }

    fn is_animating_at(&self, now: Instant) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.animator.is_animating_at(now))
    }
}

impl RenderEngineMut for GpuRenderEngine {
    fn get_mut(&mut self, id: RenderId) -> Option<&mut GpuAnimator> {
        GpuRenderEngine::get_mut(self, id)
    }
}

impl GpuRenderEngine {
    #[inline]
    #[must_use]
    pub fn settled_tick(&self, now: Instant) -> u64 {
        if self.is_animating_at(now) {
            self.tick_at(now)
        } else {
            SETTLED_TICK
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::GpuFrame;
    use common::enums::Easing;
    use common::GpuProperty;
    use std::time::Duration;

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn engine_presents_changed_frames_and_stops_when_settled() {
        let start = Instant::now();
        let mut animator = GpuAnimator::new_at(start);
        animator.set_at(GpuProperty::Opacity, 0.0, start);
        animator.animate_at(
            GpuProperty::Opacity,
            1.0,
            Duration::from_millis(100),
            Easing::Linear,
            start,
        );

        let mut engine = GpuRenderEngine::new_at(start);
        let id = engine.insert(animator);

        let first = engine.advance(start);
        assert!(first.active);
        assert_eq!(first.frames.len(), 1);
        assert_eq!(first.frames[0].0, id);
        assert_eq!(first.frames[0].1.opacity, 0.0);

        let last = engine.advance(at(start, 100));
        assert!(!last.active);
        assert_eq!(
            last.frames.last().map(|(_, frame)| frame.opacity),
            Some(1.0)
        );

        let extra = engine.advance(at(start, 200));
        assert!(extra.frames.is_empty());
    }

    #[test]
    fn engine_presents_an_initial_idle_animator_once() {
        let start = Instant::now();
        let mut engine = GpuRenderEngine::new_at(start);
        let _ = engine.insert(GpuAnimator::new_at(start));

        let tick = engine.advance(start);
        assert_eq!(tick.frames.len(), 1);
        assert_eq!(tick.frames[0].1, GpuFrame::identity());
        assert!(!tick.active);
    }

    #[test]
    fn engine_mutations_are_presented_on_the_next_advance() {
        let start = Instant::now();
        let mut engine = GpuRenderEngine::new_at(start);
        let id = engine.insert(GpuAnimator::new_at(start));

        let _ = engine.advance(start);
        engine.get_mut(id).expect("animator is registered").set_at(
            GpuProperty::CornerRadius,
            12.0,
            start,
        );

        let tick = engine.advance(at(start, 1));
        assert_eq!(
            tick.frames.last().map(|(_, frame)| frame.corner_radius),
            Some(12.0)
        );
    }

    #[test]
    fn engine_removes_animators_by_handle() {
        let start = Instant::now();
        let mut engine = GpuRenderEngine::new_at(start);
        let id = engine.insert(GpuAnimator::new_at(start));
        assert_eq!(engine.len(), 1);

        assert!(engine.remove(id).is_some());
        assert!(engine.is_empty());
        assert!(engine.get(id).is_none());
    }
}
