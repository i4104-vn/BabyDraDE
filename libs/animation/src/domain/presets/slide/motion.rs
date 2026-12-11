use crate::domain::{AnimationSpec, SlotId};
use common::enums::Easing;
use common::GpuProperty;
use common::SlideDirection;
use std::time::Duration;

pub fn slide_in(direction: SlideDirection, distance: i32, duration: Duration) -> AnimationSpec {
    let (offset_x, offset_y) = direction.offset(distance);
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Opacity, 0.0)
        .set(GpuProperty::TranslateX, offset_x)
        .set(GpuProperty::TranslateY, offset_y)
        .animate(GpuProperty::Opacity, 1.0, duration, Easing::EaseOutCubic)
        .animate(GpuProperty::TranslateX, 0.0, duration, Easing::EaseOutCubic)
        .animate(GpuProperty::TranslateY, 0.0, duration, Easing::EaseOutCubic);
    spec
}

pub fn slide_out(
    direction: SlideDirection,
    distance: i32,
    from_opacity: f64,
    duration: Duration,
) -> AnimationSpec {
    let (offset_x, offset_y) = direction.offset(distance);
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Opacity, from_opacity)
        .animate(GpuProperty::Opacity, 0.0, duration, Easing::EaseOutCubic)
        .animate(
            GpuProperty::TranslateX,
            offset_x,
            duration,
            Easing::EaseOutCubic,
        )
        .animate(
            GpuProperty::TranslateY,
            offset_y,
            duration,
            Easing::EaseOutCubic,
        );
    spec
}
