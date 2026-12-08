use services::config::{load_display_config, models::MonitorOrientation};
use smithay::utils::{Physical, Size, Transform};

pub(crate) fn configured_transform(connector: &str) -> Option<Transform> {
    to_transform(load_display_config().orientation_for(connector))
}

pub(crate) fn to_transform(orientation: Option<MonitorOrientation>) -> Option<Transform> {
    orientation.map(|orientation| match orientation {
        MonitorOrientation::Normal => Transform::Normal,
        MonitorOrientation::Rotate90 => Transform::_90,
        MonitorOrientation::Rotate180 => Transform::_180,
        MonitorOrientation::Rotate270 => Transform::_270,
        MonitorOrientation::Flipped => Transform::Flipped,
        MonitorOrientation::Flipped90 => Transform::Flipped90,
        MonitorOrientation::Flipped180 => Transform::Flipped180,
        MonitorOrientation::Flipped270 => Transform::Flipped270,
    })
}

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
