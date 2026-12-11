use crate::domain::{AnimationSpec, SlotId};
use common::constants::visual::animation::{POP_START_OFFSET_Y, POP_START_SCALE};
use common::enums::Easing;
use common::GpuProperty;
use std::time::Duration;

pub fn pop(duration: Duration) -> AnimationSpec {
    pop_after(Duration::ZERO, duration)
}

pub fn pop_after(delay: Duration, duration: Duration) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Opacity, 0.0)
        .set(GpuProperty::TranslateY, POP_START_OFFSET_Y)
        .set(GpuProperty::ScaleX, POP_START_SCALE)
        .set(GpuProperty::ScaleY, POP_START_SCALE)
        .animate_after(
            GpuProperty::Opacity,
            1.0,
            delay,
            duration / 2,
            Easing::EaseOutCubic,
        )
        .animate_after(
            GpuProperty::TranslateY,
            0.0,
            delay,
            duration,
            Easing::EaseOutBack,
        )
        .animate_after(
            GpuProperty::ScaleX,
            1.0,
            delay,
            duration,
            Easing::EaseOutBack,
        )
        .animate_after(
            GpuProperty::ScaleY,
            1.0,
            delay,
            duration,
            Easing::EaseOutBack,
        );
    spec
}
