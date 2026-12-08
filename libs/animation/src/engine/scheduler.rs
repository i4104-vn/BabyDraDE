use super::animator::GpuAnimator;
use super::frame::GpuFrame;
use crate::tick::SETTLED_TICK;
use crate::time::clock::tick_between;
use std::time::Instant;

/// Stable handle for an animator owned by [`GpuAnimationEngine`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[must_use = "the handle is required to retarget or remove the animator"]
pub struct GpuAnimationId(u64);

impl GpuAnimationId {
    /// Returns the numeric handle value.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Result of advancing a [`GpuAnimationEngine`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "the tick reports whether the frame clock should continue"]
pub struct GpuTick {
    /// Whether at least one animator is still moving.
    pub active: bool,
    /// Monotonic microsecond tick while active, or [`SETTLED_TICK`] at rest.
    pub tick: u64,
}

impl GpuTick {
    /// The tick reported when no animator is active.
    pub const IDLE: Self = Self {
        active: false,
        tick: SETTLED_TICK,
    };

    /// Returns `true` when every animator is at rest.
    #[inline]
    #[must_use]
    pub const fn is_settled(self) -> bool {
        !self.active
    }
}

/// A GPU presentation target driven by [`GpuAnimationEngine::drive`].
///
/// Implementations must present the frame through their GPU renderer. They must
/// not write the frame into CPU-only layout properties or rasterize it into a
/// CPU buffer; doing so defeats the purpose of the engine.
pub trait GpuAnimationSink {
    /// Presents `frame` for `id` through the GPU renderer.
    fn present_gpu(&mut self, id: GpuAnimationId, frame: GpuFrame);
}

#[derive(Debug)]
struct GpuEngineEntry {
    animator: GpuAnimator,
    last_revision: Option<u64>,
    was_animating: bool,
}

impl GpuEngineEntry {
    fn new(animator: GpuAnimator) -> Self {
        Self {
            animator,
            last_revision: None,
            was_animating: false,
        }
    }
}

/// Scheduler for any number of [`GpuAnimator`] instances.
///
/// The engine owns no renderer. Each [`Self::advance`] call samples the active
/// animators and yields only the frames that changed, which the caller presents
/// through a GPU compositor. A frame clock should keep calling `advance` while
/// [`GpuTick::active`] is true, and stop when it becomes false.
#[derive(Debug)]
pub struct GpuAnimationEngine {
    started_at: Instant,
    next_id: u64,
    entries: Vec<(GpuAnimationId, GpuEngineEntry)>,
}

impl Default for GpuAnimationEngine {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl GpuAnimationEngine {
    /// Creates an empty engine.
    #[inline]
    #[must_use]
    pub fn new() -> Self {
        Self::new_at(Instant::now())
    }

    /// Creates an empty engine with `now` as its tick baseline.
    ///
    /// Passing the frame clock instant keeps tick values deterministic for
    /// frame loops and tests.
    #[must_use]
    pub fn new_at(now: Instant) -> Self {
        Self {
            started_at: now,
            next_id: 1,
            entries: Vec::new(),
        }
    }

    /// Adds an animator and returns its stable handle.
    #[must_use]
    pub fn insert(&mut self, animator: GpuAnimator) -> GpuAnimationId {
        let id = GpuAnimationId(self.next_id);
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.entries.push((id, GpuEngineEntry::new(animator)));
        id
    }

    /// Removes and returns the animator registered under `id`.
    pub fn remove(&mut self, id: GpuAnimationId) -> Option<GpuAnimator> {
        let index = self
            .entries
            .iter()
            .position(|(entry_id, _)| *entry_id == id)?;
        Some(self.entries.swap_remove(index).1.animator)
    }

    /// Returns the animator registered under `id`.
    #[must_use]
    pub fn get(&self, id: GpuAnimationId) -> Option<&GpuAnimator> {
        self.entries
            .iter()
            .find(|(entry_id, _)| *entry_id == id)
            .map(|(_, entry)| &entry.animator)
    }

    /// Returns the animator registered under `id` for mutation.
    #[must_use]
    pub fn get_mut(&mut self, id: GpuAnimationId) -> Option<&mut GpuAnimator> {
        self.entries
            .iter_mut()
            .find(|(entry_id, _)| *entry_id == id)
            .map(|(_, entry)| &mut entry.animator)
    }

    /// Returns the number of registered animators.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when no animator is registered.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Removes every animator while keeping handle generation monotonic.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Iterates over every registered handle and animator.
    pub fn iter(&self) -> impl Iterator<Item = (GpuAnimationId, &GpuAnimator)> + '_ {
        self.entries
            .iter()
            .map(|(id, entry)| (*id, &entry.animator))
    }

    /// Returns whether any registered animator is still moving at `now`.
    #[must_use]
    pub fn is_animating_at(&self, now: Instant) -> bool {
        self.entries
            .iter()
            .any(|(_, entry)| entry.animator.is_animating_at(now))
    }

    /// Samples every animator and presents changed frames to `present`.
    ///
    /// A settled animator is presented exactly once after its final frame so the
    /// target always receives the terminal value, but never again until its
    /// revision changes.
    #[must_use]
    pub fn advance<F>(&mut self, now: Instant, mut present: F) -> GpuTick
    where
        F: FnMut(GpuAnimationId, GpuFrame),
    {
        let mut active = false;

        for (id, entry) in &mut self.entries {
            let animating = entry.animator.is_animating_at(now);
            let revision = entry.animator.revision();
            let changed = entry.last_revision != Some(revision);

            if changed || animating || entry.was_animating {
                present(*id, entry.animator.frame_at(now));
            }

            entry.last_revision = Some(revision);
            entry.was_animating = animating;
            active |= animating;
        }

        GpuTick {
            active,
            tick: if active {
                tick_between(self.started_at, now)
            } else {
                SETTLED_TICK
            },
        }
    }

    /// Presents changed frames through a [`GpuAnimationSink`].
    #[must_use]
    pub fn drive<S>(&mut self, now: Instant, sink: &mut S) -> GpuTick
    where
        S: GpuAnimationSink,
    {
        self.advance(now, |id, frame| sink.present_gpu(id, frame))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curves::Easing;
    use crate::engine::GpuProperty;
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

        let mut engine = GpuAnimationEngine::new_at(start);
        let id = engine.insert(animator);

        let mut first = Vec::new();
        let tick = engine.advance(start, |frame_id, frame| {
            first.push((frame_id, frame));
        });
        assert!(tick.active);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].0, id);
        assert_eq!(first[0].1.opacity, 0.0);

        let mut last = None;
        let tick = engine.advance(at(start, 100), |_, frame| {
            last = Some(frame);
        });
        assert!(tick.is_settled());
        assert_eq!(tick.tick, SETTLED_TICK);
        assert_eq!(last.map(|frame| frame.opacity), Some(1.0));

        let mut extra = 0;
        let _ = engine.advance(at(start, 200), |_, _| extra += 1);
        assert_eq!(extra, 0);
    }

    #[test]
    fn engine_presents_an_initial_idle_animator_once() {
        let start = Instant::now();
        let mut engine = GpuAnimationEngine::new_at(start);
        let _ = engine.insert(GpuAnimator::new_at(start));

        let mut frames = 0;
        let tick = engine.advance(start, |_, frame| {
            assert_eq!(frame, GpuFrame::identity());
            frames += 1;
        });

        assert_eq!(frames, 1);
        assert_eq!(tick, GpuTick::IDLE);
    }

    #[test]
    fn engine_mutations_are_presented_on_the_next_advance() {
        let start = Instant::now();
        let mut engine = GpuAnimationEngine::new_at(start);
        let id = engine.insert(GpuAnimator::new_at(start));

        let _ = engine.advance(start, |_, _| {});
        engine.get_mut(id).expect("animator is registered").set_at(
            GpuProperty::CornerRadius,
            12.0,
            start,
        );

        let mut corner = None;
        let _ = engine.advance(at(start, 1), |_, frame| corner = Some(frame.corner_radius));
        assert_eq!(corner, Some(12.0));
    }

    #[test]
    fn engine_removes_animators_by_handle() {
        let start = Instant::now();
        let mut engine = GpuAnimationEngine::new_at(start);
        let id = engine.insert(GpuAnimator::new_at(start));
        assert_eq!(engine.len(), 1);

        assert!(engine.remove(id).is_some());
        assert!(engine.is_empty());
        assert!(engine.get(id).is_none());
    }
}
