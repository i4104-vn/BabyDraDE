use crate::application::render::{RenderEngine, RenderId};
use crate::domain::{AnimationSource, AnimationSpec, Cancel, GpuFrame, SlotId};
use std::time::Instant;

type Callback = Box<dyn FnOnce()>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnimationHandle(u64);

impl AnimationHandle {
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

pub trait AnimationTarget {
    fn present(&mut self, frame: &GpuFrame);

    #[inline]
    fn is_alive(&self) -> bool {
        true
    }
}

pub struct TargetBinding {
    slot: SlotId,
    target: Box<dyn AnimationTarget>,
}

impl TargetBinding {
    #[must_use]
    pub fn new(slot: SlotId, target: impl AnimationTarget + 'static) -> Self {
        Self {
            slot,
            target: Box::new(target),
        }
    }

    #[inline]
    #[must_use]
    pub const fn slot(&self) -> SlotId {
        self.slot
    }
}

pub struct SourceBinding {
    slot: SlotId,
    source: Box<dyn AnimationSource>,
    target: Box<dyn AnimationTarget>,
}

impl SourceBinding {
    #[must_use]
    pub fn new(
        slot: SlotId,
        source: impl AnimationSource + 'static,
        target: impl AnimationTarget + 'static,
    ) -> Self {
        Self {
            slot,
            source: Box::new(source),
            target: Box::new(target),
        }
    }
}

pub struct PlayOptions {
    on_complete: Option<Callback>,
    on_cancel: Option<Callback>,
    cancel: Option<Box<dyn Cancel>>,
}

impl PlayOptions {
    #[must_use]
    pub fn new() -> Self {
        Self {
            on_complete: None,
            on_cancel: None,
            cancel: None,
        }
    }

    #[must_use]
    pub fn on_complete(mut self, callback: impl FnOnce() + 'static) -> Self {
        self.on_complete = Some(Box::new(callback));
        self
    }

    #[must_use]
    pub fn on_cancel(mut self, callback: impl FnOnce() + 'static) -> Self {
        self.on_cancel = Some(Box::new(callback));
        self
    }

    #[must_use]
    pub fn cancel(mut self, cancellation: impl Cancel + 'static) -> Self {
        self.cancel = Some(Box::new(cancellation));
        self
    }
}

impl Default for PlayOptions {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    on_complete: Option<Callback>,
    on_cancel: Option<Callback>,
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

    fn take_callback(&mut self) -> Option<Callback> {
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
    pending: Vec<Callback>,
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
        source: impl AnimationSource + 'static,
        target: TargetBinding,
        options: PlayOptions,
    ) -> AnimationHandle {
        self.play_sources(
            vec![SourceBinding {
                slot: target.slot,
                source: Box::new(source),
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
    pub fn take_pending(&mut self) -> Vec<Callback> {
        std::mem::take(&mut self.pending)
    }

    fn next_handle(&mut self) -> AnimationHandle {
        let handle = AnimationHandle(self.next_handle);
        self.next_handle = self.next_handle.wrapping_add(1).max(1);
        handle
    }
}
