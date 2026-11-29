
use crate::modules::shell::screenshot::models::CaptureState;

static CAPTURE_REQUESTED: CaptureState = CaptureState::new();

fn rgba_to_argb32(rgba: &mut [u8]) {
    for pixel in rgba.as_chunks_mut::<4>().0.iter_mut() {
        pixel.swap(0, 2);
    }
}

pub(crate) fn trigger() {
    CAPTURE_REQUESTED.request();
}

pub(crate) fn take_requested() -> bool {
    CAPTURE_REQUESTED.take()
}

pub(crate) use render::capture_screen;

mod render;

mod transform;

mod tests {
    #[allow(unused_imports)]
    use smithay::utils::{Size, Transform};

    #[allow(unused_imports)]
    use super::transform::transform_matrix;
    #[allow(unused_imports)]
    use super::*;
    #[allow(unused_imports)]
    use smithay::utils::{Physical, Point};

    #[test]
    fn rgba_conversion_keeps_rows_top_down() {
        let mut rgba = vec![
            255, 0, 0, 255, 0, 255, 0, 255, 
            0, 0, 255, 255, 255, 255, 255, 255, 
        ];
        rgba_to_argb32(&mut rgba);

        assert_eq!(&rgba[0..4], &[0, 0, 255, 255]);
        assert_eq!(&rgba[4..8], &[0, 255, 0, 255]);
        assert_eq!(&rgba[8..12], &[255, 0, 0, 255]);
        assert_eq!(&rgba[12..16], &[255, 255, 255, 255]);
    }

    #[test]
    fn transform_matrix_matches_smithay_point_mapping() {
        let (w, h) = (13, 7);
        let area = Size::<i32, Physical>::from((w, h));
        let transforms = [
            Transform::Normal,
            Transform::_90,
            Transform::_180,
            Transform::_270,
            Transform::Flipped,
            Transform::Flipped90,
            Transform::Flipped180,
            Transform::Flipped270,
        ];

        for transform in transforms {
            let (a, b, c, d, tx, ty) = transform_matrix(transform, w, h);
            for x in 0..=w {
                for y in 0..=h {
                    let expected =
                        transform.transform_point_in(Point::<i32, Physical>::from((x, y)), &area);
                    let actual = (
                        (a * x as f64 + c * y as f64 + tx) as i32,
                        (b * x as f64 + d * y as f64 + ty) as i32,
                    );
                    assert_eq!(
                        actual,
                        (expected.x, expected.y),
                        "transform {:?}",
                        transform
                    );
                }
            }
        }
    }
}
