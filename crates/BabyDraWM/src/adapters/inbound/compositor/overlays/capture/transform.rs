use smithay::utils::Transform;

pub(crate) fn transform_matrix(
    transform: Transform,
    w: i32,
    h: i32,
) -> (f64, f64, f64, f64, f64, f64) {
    let (w, h) = (f64::from(w), f64::from(h));
    match transform {
        Transform::Normal => (1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        Transform::_90 => (0.0, 1.0, -1.0, 0.0, h, 0.0),
        Transform::_180 => (-1.0, 0.0, 0.0, -1.0, w, h),
        Transform::_270 => (0.0, -1.0, 1.0, 0.0, 0.0, w),
        Transform::Flipped => (-1.0, 0.0, 0.0, 1.0, w, 0.0),
        Transform::Flipped90 => (0.0, 1.0, 1.0, 0.0, 0.0, 0.0),
        Transform::Flipped180 => (1.0, 0.0, 0.0, -1.0, 0.0, h),
        Transform::Flipped270 => (0.0, -1.0, -1.0, 0.0, h, w),
    }
}
