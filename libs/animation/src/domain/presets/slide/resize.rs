use crate::domain::{AnimationSpec, SlotId};
use common::constants::visual::animation::{POP_START_OFFSET_Y, POP_START_SCALE};
use common::enums::Easing;
use common::GpuProperty;
use std::time::Duration;

pub fn resize_width(from: i32, to: i32, duration: Duration) -> AnimationSpec {
    let from = from.max(0);
    let to = to.max(0);
    let base = from.max(to);
    scaled(
        ratio(from, base),
        1.0,
        ratio(to, base),
        1.0,
        1.0,
        1.0,
        duration,
    )
}

pub fn resize_width_fade(from: i32, to: i32, duration: Duration) -> AnimationSpec {
    let from = from.max(0);
    let to = to.max(0);
    let base = from.max(to);
    let from_opacity = if from == 0 { 0.0 } else { 1.0 };
    let to_opacity = if to == 0 { 0.0 } else { 1.0 };
    scaled(
        ratio(from, base),
        1.0,
        ratio(to, base),
        1.0,
        from_opacity,
        to_opacity,
        duration,
    )
}

pub fn resize_width_pop(from: i32, to: i32, duration: Duration) -> AnimationSpec {
    let from = from.max(0);
    let to = to.max(0);
    let base = from.max(to);
    let from_opacity = if from == 0 { 0.0 } else { 1.0 };
    let from_scale_y = if from == 0 { POP_START_SCALE } else { 1.0 };
    let from_offset_y = if from == 0 { POP_START_OFFSET_Y } else { 0.0 };
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Opacity, from_opacity)
        .set(GpuProperty::ScaleX, ratio(from, base))
        .set(GpuProperty::ScaleY, from_scale_y)
        .set(GpuProperty::TranslateY, from_offset_y)
        .animate(
            GpuProperty::Opacity,
            1.0,
            duration / 2,
            Easing::EaseOutCubic,
        )
        .animate(
            GpuProperty::ScaleX,
            ratio(to, base),
            duration,
            Easing::EaseOutCubic,
        )
        .animate(GpuProperty::ScaleY, 1.0, duration, Easing::EaseOutBack)
        .animate(GpuProperty::TranslateY, 0.0, duration, Easing::EaseOutBack);
    spec
}

pub fn resize_size(
    from_width: i32,
    from_height: i32,
    to_width: i32,
    to_height: i32,
    duration: Duration,
) -> AnimationSpec {
    let from_width = from_width.max(0);
    let from_height = from_height.max(0);
    let to_width = to_width.max(0);
    let to_height = to_height.max(0);
    let base_width = from_width.max(to_width);
    let base_height = from_height.max(to_height);
    let to_opacity = if to_width == 0 || to_height == 0 {
        0.0
    } else {
        1.0
    };
    scaled(
        ratio(from_width, base_width),
        ratio(from_height, base_height),
        ratio(to_width, base_width),
        ratio(to_height, base_height),
        1.0,
        to_opacity,
        duration,
    )
}

fn scaled(
    from_scale_x: f64,
    from_scale_y: f64,
    to_scale_x: f64,
    to_scale_y: f64,
    from_opacity: f64,
    to_opacity: f64,
    duration: Duration,
) -> AnimationSpec {
    let mut spec = AnimationSpec::new();
    spec.layer(SlotId::MAIN)
        .set(GpuProperty::Opacity, from_opacity)
        .set(GpuProperty::ScaleX, from_scale_x)
        .set(GpuProperty::ScaleY, from_scale_y)
        .animate(
            GpuProperty::Opacity,
            to_opacity,
            duration,
            Easing::EaseOutCubic,
        )
        .animate(
            GpuProperty::ScaleX,
            to_scale_x,
            duration,
            Easing::EaseOutCubic,
        )
        .animate(
            GpuProperty::ScaleY,
            to_scale_y,
            duration,
            Easing::EaseOutCubic,
        );
    spec
}

fn ratio(value: i32, base: i32) -> f64 {
    if base == 0 {
        1.0
    } else {
        value as f64 / base as f64
    }
}
