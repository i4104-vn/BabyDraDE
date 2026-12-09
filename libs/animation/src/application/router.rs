use crate::application::ports::{
    AnimationHandle, AnimationTarget, PendingCallback, PlayOptions, RenderEngine, RenderId,
    SourceBinding, TargetBinding,
};
use crate::domain::{AnimationSource, AnimationSpec, Cancel, GpuFrame, SlotId};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum RunningStatus {
    Active,
    Cancelled,
}

enum LayerSource {
    Gpu(RenderId),
    Custom(Box<dyn AnimationSource>, Option<GpuFrame>),
}

struct LayerRun {
    slot: SlotId,
    target: Box<dyn AnimationTarget>,
    source: LayerSource,
}

impl LayerRun {
    fn render_id(&self) -> Option<RenderId> {
        match self.source {
            LayerSource::Gpu(id) => Some(id),
            LayerSource::Custom(..) => None,
        }
    }

    fn is_animating(&self, engine: &dyn RenderEngine, now: Instant) -> bool {
        match &self.source {
            LayerSource::Gpu(id) => engine
                .get(*id)
                .is_some_and(|animator| animator.is_animating_at(now)),
            LayerSource::Custom(source, _) => source.is_animating_at(now),
        }
    }

    fn sample(&self, engine: &dyn RenderEngine, now: Instant) -> Option<GpuFrame> {
        match &self.source {
            LayerSource::Gpu(id) => engine.get(*id).map(|animator| animator.frame_at(now)),
            LayerSource::Custom(source, _) => Some(source.frame_at(now)),
        }
    }

    fn present_custom(&mut self, now: Instant) {
        let LayerSource::Custom(source, last_frame) = &mut self.source else {
            return;
        };
        let frame = source.frame_at(now);
        if last_frame.as_ref() != Some(&frame) {
            self.target.present(&frame);
            *last_frame = Some(frame);
        }
    }

    fn unregister(&self, engine: &mut dyn RenderEngine) {
        if let LayerSource::Gpu(id) = self.source {
            let _ = engine.remove(id);
        }
    }
}

struct RunningAnimation {
    handle: AnimationHandle,
    layers: Vec<LayerRun>,
    status: RunningStatus,
    on_complete: Option<PendingCallback>,
    on_cancel: Option<PendingCallback>,
    cancel: Option<Box<dyn Cancel>>,
}

impl RunningAnimation {
    fn is_cancelled_now(&self) -> bool {
        self.cancel
            .as_ref()
            .is_some_and(|cancellation| cancellation.is_cancelled())
            || self.layers.iter().any(|layer| !layer.target.is_alive())
    }

    fn is_settled(&self, engine: &dyn RenderEngine, now: Instant) -> bool {
        self.layers
            .iter()
            .all(|layer| !layer.is_animating(engine, now))
    }

    fn take_callback(&mut self) -> Option<PendingCallback> {
        if self.status == RunningStatus::Cancelled {
            self.on_cancel.take()
        } else {
            self.on_complete.take()
        }
    }

    fn unregister(&self, engine: &mut dyn RenderEngine) {
        for layer in &self.layers {
            layer.unregister(&mut *engine);
        }
    }
}

pub struct AnimationRouter {
    engine: Box<dyn RenderEngine>,
    animations: Vec<RunningAnimation>,
    pending: Vec<PendingCallback>,
    next_handle: u64,
}

impl AnimationRouter {
    #[must_use]
    pub fn new(engine: impl RenderEngine + 'static) -> Self {
        Self {
            engine: Box::new(engine),
            animations: Vec::new(),
            pending: Vec::new(),
            next_handle: 1,
        }
    }

    #[must_use]
    pub fn play(
        &mut self,
        animation: AnimationSpec,
        targets: Vec<TargetBinding>,
        options: PlayOptions,
    ) -> AnimationHandle {
        self.play_at(Instant::now(), animation, targets, options)
    }

    pub fn play_at(
        &mut self,
        now: Instant,
        animation: AnimationSpec,
        mut targets: Vec<TargetBinding>,
        options: PlayOptions,
    ) -> AnimationHandle {
        let handle = self.next_handle();
        let mut layers = Vec::new();

        for (slot, layer) in animation.layers() {
            if layer.is_empty() {
                continue;
            }
            let Some(index) = targets.iter().position(|binding| binding.slot == slot) else {
                continue;
            };
            let binding = targets.remove(index);
            let Some(animator) = animation.animator_at(slot, now) else {
                continue;
            };
            let id = self.engine.insert(animator);
            layers.push(LayerRun {
                slot,
                target: binding.target,
                source: LayerSource::Gpu(id),
            });
        }

        self.start(handle, layers, options)
    }

    #[must_use]
    pub fn play_source(
        &mut self,
        source: Box<dyn AnimationSource>,
        target: TargetBinding,
        options: PlayOptions,
    ) -> AnimationHandle {
        self.play_sources(
            vec![SourceBinding {
                slot: target.slot,
                source,
                target: target.target,
            }],
            options,
        )
    }

    #[must_use]
    pub fn play_sources(
        &mut self,
        sources: Vec<SourceBinding>,
        options: PlayOptions,
    ) -> AnimationHandle {
        let handle = self.next_handle();
        let layers = sources
            .into_iter()
            .map(|binding| LayerRun {
                slot: binding.slot,
                target: binding.target,
                source: LayerSource::Custom(binding.source, None),
            })
            .collect();
        self.start(handle, layers, options)
    }

    fn start(
        &mut self,
        handle: AnimationHandle,
        layers: Vec<LayerRun>,
        options: PlayOptions,
    ) -> AnimationHandle {
        let PlayOptions {
            on_complete,
            on_cancel,
            cancel,
        } = options;
        let mut animation = RunningAnimation {
            handle,
            layers,
            status: RunningStatus::Active,
            on_complete,
            on_cancel,
            cancel,
        };

        if animation.layers.is_empty() && !animation.is_cancelled_now() {
            self.pending.extend(animation.on_complete.take());
            return handle;
        }

        if animation.is_cancelled_now() {
            animation.status = RunningStatus::Cancelled;
            animation.unregister(&mut *self.engine);
            self.pending.extend(animation.on_cancel.take());
            return handle;
        }

        self.animations.push(animation);
        handle
    }

    pub fn advance(&mut self, now: Instant) -> bool {
        for animation in &mut self.animations {
            if animation.status == RunningStatus::Active && animation.is_cancelled_now() {
                animation.status = RunningStatus::Cancelled;
            }
        }

        let tick = self.engine.advance(now);
        for (id, frame) in tick.frames {
            for animation in &mut self.animations {
                if animation.status != RunningStatus::Active {
                    continue;
                }
                if let Some(layer) = animation
                    .layers
                    .iter_mut()
                    .find(|layer| layer.render_id() == Some(id))
                {
                    layer.target.present(&frame);
                    break;
                }
            }
        }

        for animation in &mut self.animations {
            if animation.status != RunningStatus::Active {
                continue;
            }
            for layer in &mut animation.layers {
                layer.present_custom(now);
            }
        }

        let finished = self
            .animations
            .iter()
            .filter(|animation| {
                animation.status == RunningStatus::Cancelled
                    || animation.is_settled(&*self.engine, now)
            })
            .map(|animation| animation.handle)
            .collect::<Vec<_>>();

        for handle in finished {
            if let Some(index) = self
                .animations
                .iter()
                .position(|animation| animation.handle == handle)
            {
                let mut animation = self.animations.remove(index);
                animation.unregister(&mut *self.engine);
                self.pending.extend(animation.take_callback());
            }
        }

        !self.animations.is_empty()
    }

    #[inline]
    pub fn cancel(&mut self, handle: AnimationHandle) {
        if let Some(index) = self
            .animations
            .iter()
            .position(|animation| animation.handle == handle)
        {
            let mut animation = self.animations.remove(index);
            animation.status = RunningStatus::Cancelled;
            animation.unregister(&mut *self.engine);
            self.pending.extend(animation.on_cancel.take());
        }
    }

    #[must_use]
    pub fn is_running(&self, handle: AnimationHandle) -> bool {
        self.animations
            .iter()
            .any(|animation| animation.handle == handle)
    }

    #[must_use]
    pub fn sample(&self, handle: AnimationHandle, slot: SlotId, now: Instant) -> Option<GpuFrame> {
        let animation = self
            .animations
            .iter()
            .find(|animation| animation.handle == handle)?;
        animation
            .layers
            .iter()
            .find(|layer| layer.slot == slot)?
            .sample(&*self.engine, now)
    }

    #[must_use]
    pub fn is_animating_at(&self, now: Instant) -> bool {
        self.engine.is_animating_at(now)
            || self.animations.iter().any(|animation| {
                animation.layers.iter().any(|layer| {
                    matches!(
                        &layer.source,
                        LayerSource::Custom(source, _) if source.is_animating_at(now)
                    )
                })
            })
    }

    #[must_use]
    pub fn take_pending(&mut self) -> Vec<PendingCallback> {
        std::mem::take(&mut self.pending)
    }

    fn next_handle(&mut self) -> AnimationHandle {
        let handle = AnimationHandle(self.next_handle);
        self.next_handle = self.next_handle.wrapping_add(1).max(1);
        handle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::testing::{FakeRenderEngine, FakeTarget};
    use common::enums::Easing;
    use common::GpuProperty;
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    fn tween_spec(slot: SlotId, duration: Duration) -> AnimationSpec {
        let mut spec = AnimationSpec::single(slot);
        spec.layer(slot)
            .animate(GpuProperty::Opacity, 0.5, duration, Easing::Linear);
        spec
    }

    fn drain(router: &mut AnimationRouter) -> usize {
        let pending = router.take_pending();
        let count = pending.len();
        for callback in pending {
            callback();
        }
        count
    }

    #[test]
    fn completion_fires_exactly_once_and_stops_the_handle() {
        let start = Instant::now();
        let engine = FakeRenderEngine::new();
        let probe = engine.clone();
        let mut router = AnimationRouter::new(engine);
        let completions = Rc::new(Cell::new(0));
        let counter = Rc::clone(&completions);

        let handle = router.play_at(
            start,
            tween_spec(SlotId::MAIN, Duration::from_millis(100)),
            vec![TargetBinding::new(SlotId::MAIN, FakeTarget::new())],
            PlayOptions::new().on_complete(move || counter.set(counter.get() + 1)),
        );

        assert!(router.is_running(handle));
        assert_eq!(probe.live_ids().len(), 1);

        assert!(router.advance(at(start, 50)));
        assert!(router.is_running(handle));
        assert_eq!(completions.get(), 0);

        assert!(!router.advance(at(start, 100)));
        assert!(!router.is_running(handle));
        assert_eq!(completions.get(), 0);
        assert_eq!(drain(&mut router), 1);
        assert_eq!(completions.get(), 1);

        let _ = router.advance(at(start, 200));
        assert_eq!(drain(&mut router), 0);
        assert_eq!(completions.get(), 1);
        assert!(probe.live_ids().is_empty());
    }

    #[test]
    fn cancel_fires_on_cancel_once_and_unregisters_the_engine() {
        let start = Instant::now();
        let engine = FakeRenderEngine::new();
        let probe = engine.clone();
        let mut router = AnimationRouter::new(engine);
        let cancels = Rc::new(Cell::new(0));
        let counter = Rc::clone(&cancels);

        let handle = router.play_at(
            start,
            tween_spec(SlotId::MAIN, Duration::from_millis(500)),
            vec![TargetBinding::new(SlotId::MAIN, FakeTarget::new())],
            PlayOptions::new().on_cancel(move || counter.set(counter.get() + 1)),
        );
        assert_eq!(probe.live_ids().len(), 1);

        router.cancel(handle);
        assert!(!router.is_running(handle));
        assert_eq!(drain(&mut router), 1);
        assert_eq!(cancels.get(), 1);
        assert!(probe.live_ids().is_empty());

        router.cancel(handle);
        assert_eq!(drain(&mut router), 0);
        assert_eq!(cancels.get(), 1);
    }

    #[test]
    fn a_dead_target_cancels_on_the_next_advance() {
        let start = Instant::now();
        let engine = FakeRenderEngine::new();
        let probe = engine.clone();
        let mut router = AnimationRouter::new(engine);
        let target = FakeTarget::new();
        let target_probe = target.clone();
        let cancels = Rc::new(Cell::new(0));
        let counter = Rc::clone(&cancels);

        let handle = router.play_at(
            start,
            tween_spec(SlotId::MAIN, Duration::from_millis(500)),
            vec![TargetBinding::new(SlotId::MAIN, target)],
            PlayOptions::new().on_cancel(move || counter.set(counter.get() + 1)),
        );
        assert!(router.is_running(handle));

        target_probe.set_alive(false);
        let _ = router.advance(at(start, 16));
        assert!(!router.is_running(handle));
        assert_eq!(drain(&mut router), 1);
        assert_eq!(cancels.get(), 1);
        assert!(probe.live_ids().is_empty());
    }

    #[test]
    fn a_cancel_guard_fires_on_cancel() {
        let start = Instant::now();
        let engine = FakeRenderEngine::new();
        let probe = engine.clone();
        let mut router = AnimationRouter::new(engine);
        let guard = Rc::new(Cell::new(false));
        let flag = Rc::clone(&guard);
        let cancels = Rc::new(Cell::new(0));
        let counter = Rc::clone(&cancels);

        let handle = router.play_at(
            start,
            tween_spec(SlotId::MAIN, Duration::from_millis(500)),
            vec![TargetBinding::new(SlotId::MAIN, FakeTarget::new())],
            PlayOptions::new()
                .cancel(move || flag.get())
                .on_cancel(move || counter.set(counter.get() + 1)),
        );
        assert!(router.is_running(handle));

        guard.set(true);
        let _ = router.advance(at(start, 16));
        assert!(!router.is_running(handle));
        assert_eq!(drain(&mut router), 1);
        assert_eq!(cancels.get(), 1);
        assert!(probe.live_ids().is_empty());
    }

    #[cfg(feature = "gtk")]
    #[test]
    fn the_generation_guard_cancels_via_the_cancel_option() {
        use crate::adapters::gtk::{AnimationGeneration, GenerationGuard};

        let start = Instant::now();
        let engine = FakeRenderEngine::new();
        let probe = engine.clone();
        let mut router = AnimationRouter::new(engine);
        let generation = AnimationGeneration::new();
        let guard: GenerationGuard = generation.begin();
        let cancels = Rc::new(Cell::new(0));
        let counter = Rc::clone(&cancels);

        let handle = router.play_at(
            start,
            tween_spec(SlotId::MAIN, Duration::from_millis(500)),
            vec![TargetBinding::new(SlotId::MAIN, FakeTarget::new())],
            PlayOptions::new()
                .cancel(guard)
                .on_cancel(move || counter.set(counter.get() + 1)),
        );
        assert!(router.is_running(handle));

        let _ = generation.advance();
        let _ = router.advance(at(start, 16));
        assert!(!router.is_running(handle));
        assert_eq!(drain(&mut router), 1);
        assert_eq!(cancels.get(), 1);
        assert!(probe.live_ids().is_empty());
    }

    #[test]
    fn play_all_presents_each_target_once_per_advance() {
        let start = Instant::now();
        let mut spec = AnimationSpec::new();
        spec.layer(SlotId::MAIN).animate(
            GpuProperty::Opacity,
            0.5,
            Duration::from_millis(500),
            Easing::Linear,
        );
        spec.layer(SlotId::CARD).animate(
            GpuProperty::ScaleX,
            1.5,
            Duration::from_millis(500),
            Easing::Linear,
        );

        let mut router = AnimationRouter::new(FakeRenderEngine::new());
        let main = FakeTarget::new();
        let card = FakeTarget::new();
        let main_probe = main.clone();
        let card_probe = card.clone();

        let _ = router.play_at(
            start,
            spec,
            vec![
                TargetBinding::new(SlotId::MAIN, main),
                TargetBinding::new(SlotId::CARD, card),
            ],
            PlayOptions::new(),
        );

        assert!(router.advance(at(start, 16)));
        assert_eq!(main_probe.present_count(), 1);
        assert_eq!(card_probe.present_count(), 1);

        assert!(router.advance(at(start, 32)));
        assert_eq!(main_probe.present_count(), 2);
        assert_eq!(card_probe.present_count(), 2);
    }

    #[test]
    fn a_custom_source_presents_only_when_the_frame_changes() {
        struct FrameScript {
            frames: Vec<GpuFrame>,
            calls: Cell<usize>,
        }

        impl AnimationSource for FrameScript {
            fn frame_at(&self, _now: Instant) -> GpuFrame {
                let index = self.calls.get();
                self.calls.set(index + 1);
                self.frames[index.min(self.frames.len() - 1)]
            }

            fn is_animating_at(&self, _now: Instant) -> bool {
                true
            }
        }

        let start = Instant::now();
        let first = GpuFrame {
            revision: 1,
            ..GpuFrame::identity()
        };
        let second = GpuFrame {
            revision: 2,
            ..GpuFrame::identity()
        };
        let source = FrameScript {
            frames: vec![first, first, second],
            calls: Cell::new(0),
        };

        let mut router = AnimationRouter::new(FakeRenderEngine::new());
        let target = FakeTarget::new();
        let probe = target.clone();

        let _ = router.play_source(
            Box::new(source),
            TargetBinding::new(SlotId::MAIN, target),
            PlayOptions::new(),
        );

        let _ = router.advance(start);
        assert_eq!(probe.present_count(), 1);

        let _ = router.advance(at(start, 16));
        assert_eq!(probe.present_count(), 1);

        let _ = router.advance(at(start, 32));
        assert_eq!(probe.present_count(), 2);
        assert_eq!(probe.frames()[1].revision, 2);
    }

    #[test]
    fn a_finished_handle_is_no_longer_running() {
        let start = Instant::now();
        let mut router = AnimationRouter::new(FakeRenderEngine::new());

        let handle = router.play_at(
            start,
            tween_spec(SlotId::MAIN, Duration::from_millis(100)),
            vec![TargetBinding::new(SlotId::MAIN, FakeTarget::new())],
            PlayOptions::new(),
        );
        assert!(router.is_running(handle));

        let _ = router.advance(at(start, 100));
        assert!(!router.is_running(handle));
    }

    #[test]
    fn boxed_sources_are_stored_without_reboxing() {
        struct Marker;

        impl AnimationSource for Marker {
            fn frame_at(&self, _now: Instant) -> GpuFrame {
                GpuFrame::identity()
            }

            fn is_animating_at(&self, _now: Instant) -> bool {
                true
            }
        }

        let binding_boxed: Box<dyn AnimationSource> = Box::new(Marker);
        let binding_raw = &*binding_boxed as *const dyn AnimationSource as *const ();
        let binding = SourceBinding::from_boxed(SlotId::MAIN, binding_boxed, FakeTarget::new());
        let binding_stored = &*binding.source as *const dyn AnimationSource as *const ();
        assert_eq!(binding_raw, binding_stored);

        let play_boxed: Box<dyn AnimationSource> = Box::new(Marker);
        let play_raw = &*play_boxed as *const dyn AnimationSource as *const ();

        let mut router = AnimationRouter::new(FakeRenderEngine::new());
        let handle = router.play_source(
            play_boxed,
            TargetBinding::new(SlotId::MAIN, FakeTarget::new()),
            PlayOptions::new(),
        );

        let stored = match &router.animations[0].layers[0].source {
            LayerSource::Custom(source, _) => &**source as *const dyn AnimationSource as *const (),
            LayerSource::Gpu(_) => panic!("expected a custom source"),
        };
        assert_eq!(play_raw, stored);
        assert!(router.is_running(handle));
    }
}
