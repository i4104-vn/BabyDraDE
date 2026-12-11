use crate::domain::{AnimationSource, GpuFrame, SlotId};

pub trait AnimationTarget {
    fn present(&mut self, frame: &GpuFrame);

    #[inline]
    fn is_alive(&self) -> bool {
        true
    }
}

pub struct TargetBinding {
    pub(in crate::application) slot: SlotId,
    pub(in crate::application) target: Box<dyn AnimationTarget>,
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
    pub(in crate::application) slot: SlotId,
    pub(in crate::application) source: Box<dyn AnimationSource>,
    pub(in crate::application) target: Box<dyn AnimationTarget>,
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

    #[must_use]
    pub fn from_boxed(
        slot: SlotId,
        source: Box<dyn AnimationSource>,
        target: impl AnimationTarget + 'static,
    ) -> Self {
        Self {
            slot,
            source,
            target: Box::new(target),
        }
    }
}
