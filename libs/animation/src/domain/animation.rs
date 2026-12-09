use crate::domain::frame::GpuFrame;
use crate::domain::property::GpuAnimator;
use common::enums::Easing;
use common::GpuProperty;
use common::SpringConfig;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SlotId(&'static str);

impl SlotId {
    pub const MAIN: Self = Self("main");
    pub const BACKDROP: Self = Self("backdrop");
    pub const CARD: Self = Self("card");
    pub const CONTENT: Self = Self("content");

    #[inline]
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    #[inline]
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum TrackInstruction {
    Set {
        property: GpuProperty,
        value: f64,
    },
    Tween {
        property: GpuProperty,
        to: f64,
        delay: Duration,
        duration: Duration,
        easing: Easing,
    },
    Spring {
        property: GpuProperty,
        to: f64,
        delay: Duration,
        config: SpringConfig,
    },
}

impl TrackInstruction {
    fn apply(self, animator: &mut GpuAnimator, now: Instant) {
        match self {
            Self::Set { property, value } => animator.set_at(property, value, now),
            Self::Tween {
                property,
                to,
                delay,
                duration,
                easing,
            } => animator.animate_after_at(property, to, delay, duration, easing, now),
            Self::Spring {
                property,
                to,
                delay,
                config,
            } => animator.spring_after_at(property, to, delay, config, now),
        }
    }

    #[must_use]
    fn span(self) -> Duration {
        match self {
            Self::Set { .. } => Duration::ZERO,
            Self::Tween {
                delay, duration, ..
            } => delay.saturating_add(duration),
            Self::Spring { delay, .. } => delay,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LayerSpec {
    tracks: Vec<TrackInstruction>,
}

impl LayerSpec {
    pub fn set(&mut self, property: GpuProperty, value: f64) -> &mut Self {
        self.tracks.push(TrackInstruction::Set { property, value });
        self
    }

    pub fn animate(
        &mut self,
        property: GpuProperty,
        to: f64,
        duration: Duration,
        easing: Easing,
    ) -> &mut Self {
        self.animate_after(property, to, Duration::ZERO, duration, easing)
    }

    pub fn animate_after(
        &mut self,
        property: GpuProperty,
        to: f64,
        delay: Duration,
        duration: Duration,
        easing: Easing,
    ) -> &mut Self {
        self.tracks.push(TrackInstruction::Tween {
            property,
            to,
            delay,
            duration,
            easing,
        });
        self
    }

    pub fn spring(&mut self, property: GpuProperty, to: f64, config: SpringConfig) -> &mut Self {
        self.spring_after(property, to, Duration::ZERO, config)
    }

    pub fn spring_after(
        &mut self,
        property: GpuProperty,
        to: f64,
        delay: Duration,
        config: SpringConfig,
    ) -> &mut Self {
        self.tracks.push(TrackInstruction::Spring {
            property,
            to,
            delay,
            config,
        });
        self
    }

    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    fn apply(&self, animator: &mut GpuAnimator, now: Instant) {
        for instruction in &self.tracks {
            instruction.apply(animator, now);
        }
    }

    fn duration(&self) -> Duration {
        self.tracks
            .iter()
            .map(|instruction| instruction.span())
            .max()
            .unwrap_or_default()
    }
}

#[derive(Clone, Debug, Default)]
pub struct AnimationSpec {
    layers: Vec<(SlotId, LayerSpec)>,
}

impl AnimationSpec {
    #[inline]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn single(slot: SlotId) -> Self {
        let mut spec = Self::new();
        spec.layer(slot);
        spec
    }

    pub fn layer(&mut self, slot: SlotId) -> &mut LayerSpec {
        if let Some(index) = self.layers.iter().position(|(current, _)| *current == slot) {
            return &mut self.layers[index].1;
        }
        let index = self.layers.len();
        self.layers.push((slot, LayerSpec::default()));
        &mut self.layers[index].1
    }

    #[must_use]
    pub fn get(&self, slot: SlotId) -> Option<&LayerSpec> {
        self.layers
            .iter()
            .find(|(current, _)| *current == slot)
            .map(|(_, layer)| layer)
    }

    pub fn layers(&self) -> impl Iterator<Item = (SlotId, &LayerSpec)> + '_ {
        self.layers.iter().map(|(slot, layer)| (*slot, layer))
    }

    #[must_use]
    pub fn animator_at(&self, slot: SlotId, now: Instant) -> Option<GpuAnimator> {
        let layer = self.get(slot)?;
        let mut animator = GpuAnimator::new_at(now);
        layer.apply(&mut animator, now);
        Some(animator)
    }

    pub(crate) fn animator_for(&self, slot: SlotId, now: Instant) -> GpuAnimator {
        self.animator_at(slot, now)
            .unwrap_or_else(|| GpuAnimator::new_at(now))
    }

    #[must_use]
    pub fn duration(&self) -> Duration {
        self.layers
            .iter()
            .map(|(_, layer)| layer.duration())
            .max()
            .unwrap_or_default()
    }

    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.layers.iter().all(|(_, layer)| layer.is_empty())
    }
}

pub trait AnimationSource {
    fn frame_at(&self, now: Instant) -> GpuFrame;

    fn is_animating_at(&self, now: Instant) -> bool;
}

impl AnimationSource for GpuAnimator {
    #[inline]
    fn frame_at(&self, now: Instant) -> GpuFrame {
        GpuAnimator::frame_at(self, now)
    }

    #[inline]
    fn is_animating_at(&self, now: Instant) -> bool {
        GpuAnimator::is_animating_at(self, now)
    }
}

impl<T: AnimationSource + ?Sized> AnimationSource for Box<T> {
    #[inline]
    fn frame_at(&self, now: Instant) -> GpuFrame {
        (**self).frame_at(now)
    }

    #[inline]
    fn is_animating_at(&self, now: Instant) -> bool {
        (**self).is_animating_at(now)
    }
}
