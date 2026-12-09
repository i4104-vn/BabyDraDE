use crate::domain::{AnimationSpec, SlotId};
use common::constants::visual::animation::{SHAKE_DURATION, SHAKE_START_OFFSET_X};
use common::enums::Easing;
use common::GpuProperty;

pub fn shake() -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::TranslateX, SHAKE_START_OFFSET_X)
        .animate(
            GpuProperty::TranslateX,
            0.0,
            SHAKE_DURATION,
            Easing::EaseOutElastic,
        );
    spec
}
