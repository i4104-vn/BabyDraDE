
pub(crate) use crate::shared::orientation::configured_transform;

use crate::shared::orientation::to_transform;
use services::config::load_display_config;
use smithay::utils::{Physical, Size, Transform};

pub(crate) fn primary_transform() -> Option<Transform> {
    to_transform(load_display_config().primary_orientation())
}

pub(crate) fn landscape_fallback(size: Size<i32, Physical>) -> Transform {
    if size.w < size.h {
        Transform::_90
    } else {
        Transform::Normal
    }
}
