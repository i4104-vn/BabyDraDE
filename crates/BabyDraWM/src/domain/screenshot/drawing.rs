use super::hit_test::{drawing_hit_test, is_shape_sized};
use common::constants::screenshot::{MIN_LINE_LENGTH, STROKE_PADDING};
pub(crate) use common::enums::Drawing;

pub(crate) trait DrawingExt: Sized {
    fn stroke(points: Vec<(f64, f64)>, color: (f64, f64, f64), width: f64) -> Option<Self>;
    fn rect(x: f64, y: f64, w: f64, h: f64, color: (f64, f64, f64), width: f64) -> Option<Self>;
    fn ellipse(x: f64, y: f64, w: f64, h: f64, color: (f64, f64, f64), width: f64) -> Option<Self>;
    fn line(x1: f64, y1: f64, x2: f64, y2: f64, color: (f64, f64, f64), width: f64)
        -> Option<Self>;
    fn arrow(
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self>;
    fn blur(x: f64, y: f64, w: f64, h: f64) -> Option<Self>;
    fn bounds(&self) -> (f64, f64, f64, f64);
    fn hit_test(&self, px: f64, py: f64) -> bool;
}

impl DrawingExt for Drawing {
    fn stroke(points: Vec<(f64, f64)>, color: (f64, f64, f64), width: f64) -> Option<Self> {
        (points.len() >= 2).then_some(Self::Stroke {
            points,
            color,
            width,
        })
    }

    fn rect(x: f64, y: f64, w: f64, h: f64, color: (f64, f64, f64), width: f64) -> Option<Self> {
        is_shape_sized(w, h).then_some(Self::Rect {
            x,
            y,
            w,
            h,
            color,
            width,
        })
    }

    fn ellipse(x: f64, y: f64, w: f64, h: f64, color: (f64, f64, f64), width: f64) -> Option<Self> {
        is_shape_sized(w, h).then_some(Self::Ellipse {
            x,
            y,
            w,
            h,
            color,
            width,
        })
    }

    fn line(
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        is_line_sized(x1, y1, x2, y2).then_some(Self::Line {
            x1,
            y1,
            x2,
            y2,
            color,
            width,
        })
    }

    fn arrow(
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        is_line_sized(x1, y1, x2, y2).then_some(Self::Arrow {
            x1,
            y1,
            x2,
            y2,
            color,
            width,
        })
    }

    fn blur(x: f64, y: f64, w: f64, h: f64) -> Option<Self> {
        is_shape_sized(w, h).then_some(Self::Blur { x, y, w, h })
    }

    fn bounds(&self) -> (f64, f64, f64, f64) {
        match self {
            Drawing::Stroke { points, .. } if points.is_empty() => (0.0, 0.0, 0.0, 0.0),
            Drawing::Stroke { points, width, .. } => {
                let pad = width.max(STROKE_PADDING);
                let mut min = (f64::MAX, f64::MAX);
                let mut max = (f64::MIN, f64::MIN);
                for (x, y) in points {
                    min.0 = min.0.min(*x);
                    min.1 = min.1.min(*y);
                    max.0 = max.0.max(*x);
                    max.1 = max.1.max(*y);
                }
                (
                    min.0 - pad,
                    min.1 - pad,
                    max.0 - min.0 + pad * 2.0,
                    max.1 - min.1 + pad * 2.0,
                )
            }
            Drawing::Rect { x, y, w, h, .. }
            | Drawing::Ellipse { x, y, w, h, .. }
            | Drawing::Blur { x, y, w, h } => (*x, *y, *w, *h),
            Drawing::Line {
                x1,
                y1,
                x2,
                y2,
                width,
                ..
            }
            | Drawing::Arrow {
                x1,
                y1,
                x2,
                y2,
                width,
                ..
            } => {
                let pad = width.max(STROKE_PADDING);
                (
                    x1.min(*x2) - pad,
                    y1.min(*y2) - pad,
                    (x1 - x2).abs() + pad * 2.0,
                    (y1 - y2).abs() + pad * 2.0,
                )
            }
        }
    }

    fn hit_test(&self, px: f64, py: f64) -> bool {
        drawing_hit_test(self, px, py)
    }
}

fn is_line_sized(x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
    (x2 - x1).hypot(y2 - y1) > MIN_LINE_LENGTH
}
