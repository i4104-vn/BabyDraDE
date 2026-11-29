
use services::config::{load_display_config, models::MonitorOrientation};
use smithay::utils::Transform;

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
