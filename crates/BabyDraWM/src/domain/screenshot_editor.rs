use common::constants::screenshot::{
    MIN_LINE_LENGTH, MIN_SHAPE_SIZE, SEGMENT_HIT_PAD, SHAPE_HIT_PAD, STROKE_PADDING,
};

#[derive(Clone)]
pub(crate) enum Drawing {
    Stroke {
        points: Vec<(f64, f64)>,
        color: (f64, f64, f64),
        width: f64,
    },
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: (f64, f64, f64),
        width: f64,
    },
    Ellipse {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: (f64, f64, f64),
        width: f64,
    },
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: (f64, f64, f64),
        width: f64,
    },
    Arrow {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: (f64, f64, f64),
        width: f64,
    },
    Blur {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    },
}

impl Drawing {
    pub(crate) fn stroke(
        points: Vec<(f64, f64)>,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        (points.len() >= 2).then_some(Self::Stroke {
            points,
            color,
            width,
        })
    }

    pub(crate) fn rect(
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        is_shape_sized(w, h).then_some(Self::Rect {
            x,
            y,
            w,
            h,
            color,
            width,
        })
    }

    pub(crate) fn ellipse(
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: (f64, f64, f64),
        width: f64,
    ) -> Option<Self> {
        is_shape_sized(w, h).then_some(Self::Ellipse {
            x,
            y,
            w,
            h,
            color,
            width,
        })
    }

    pub(crate) fn line(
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

    pub(crate) fn arrow(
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

    pub(crate) fn blur(x: f64, y: f64, w: f64, h: f64) -> Option<Self> {
        is_shape_sized(w, h).then_some(Self::Blur { x, y, w, h })
    }

    pub(crate) fn bounds(&self) -> (f64, f64, f64, f64) {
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

    pub(crate) fn hit_test(&self, px: f64, py: f64) -> bool {
        match self {
            Drawing::Stroke { points, width, .. } => {
                let threshold = (width / 2.0 + SEGMENT_HIT_PAD).powi(2);
                points
                    .iter()
                    .any(|(x, y)| (px - x).powi(2) + (py - y).powi(2) <= threshold)
            }
            Drawing::Rect {
                x, y, w, h, width, ..
            } => {
                let t = width / 2.0 + SHAPE_HIT_PAD;
                near_rect_outline(px, py, *x, *y, *w, *h, t)
            }
            Drawing::Ellipse {
                x, y, w, h, width, ..
            } => {
                let rx = w / 2.0;
                let ry = h / 2.0;
                if rx <= 0.0 || ry <= 0.0 {
                    return false;
                }
                let nx = (px - (x + rx)) / rx;
                let ny = (py - (y + ry)) / ry;
                let dist = (nx * nx + ny * ny).sqrt();
                ((dist - 1.0).abs() * rx.min(ry)) <= width / 2.0 + SHAPE_HIT_PAD
            }
            Drawing::Blur { x, y, w, h } => px >= *x && px <= x + w && py >= *y && py <= y + h,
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
            } => distance_to_segment(px, py, *x1, *y1, *x2, *y2) <= width / 2.0 + SEGMENT_HIT_PAD,
        }
    }
}

fn is_shape_sized(w: f64, h: f64) -> bool {
    w > MIN_SHAPE_SIZE && h > MIN_SHAPE_SIZE
}

fn is_line_sized(x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
    (x2 - x1).hypot(y2 - y1) > MIN_LINE_LENGTH
}

fn near_rect_outline(px: f64, py: f64, x: f64, y: f64, w: f64, h: f64, t: f64) -> bool {
    let inside_x = px >= x - t && px <= x + w + t;
    let inside_y = py >= y - t && py <= y + h + t;
    let on_left = (px - x).abs() <= t;
    let on_right = (px - (x + w)).abs() <= t;
    let on_top = (py - y).abs() <= t;
    let on_bottom = (py - (y + h)).abs() <= t;
    (inside_y && (on_left || on_right)) || (inside_x && (on_top || on_bottom))
}

pub(crate) fn distance_to_segment(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len_sq = dx * dx + dy * dy;
    if len_sq == 0.0 {
        return ((px - x1).powi(2) + (py - y1).powi(2)).sqrt();
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len_sq).clamp(0.0, 1.0);
    let cx = x1 + t * dx;
    let cy = y1 + t * dy;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Tool {
    Select,
    Pen,
    Rect,
    Ellipse,
    Line,
    Arrow,
    Blur,
    Eraser,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_shapes_below_the_minimum_size() {
        assert!(Drawing::rect(0.0, 0.0, 5.0, 10.0, (1.0, 0.0, 0.0), 3.0).is_none());
        assert!(Drawing::rect(0.0, 0.0, 6.0, 10.0, (1.0, 0.0, 0.0), 3.0).is_some());
        assert!(Drawing::blur(0.0, 0.0, 10.0, 5.0).is_none());
    }

    #[test]
    fn rejects_short_lines() {
        assert!(Drawing::line(0.0, 0.0, 8.0, 0.0, (1.0, 0.0, 0.0), 3.0).is_none());
        assert!(Drawing::arrow(0.0, 0.0, 8.1, 0.0, (1.0, 0.0, 0.0), 3.0).is_some());
    }

    #[test]
    fn stroke_bounds_include_padding() {
        let drawing =
            Drawing::stroke(vec![(10.0, 20.0), (30.0, 40.0)], (1.0, 0.0, 0.0), 3.0).unwrap();
        assert_eq!(drawing.bounds(), (2.0, 12.0, 36.0, 36.0));
    }

    #[test]
    fn hit_test_matches_rect_outline_and_blur_area() {
        let rect = Drawing::rect(10.0, 10.0, 100.0, 50.0, (1.0, 0.0, 0.0), 4.0).unwrap();
        assert!(rect.hit_test(10.0, 35.0));
        assert!(!rect.hit_test(60.0, 35.0));

        let blur = Drawing::blur(10.0, 10.0, 100.0, 50.0).unwrap();
        assert!(blur.hit_test(60.0, 35.0));
        assert!(!blur.hit_test(5.0, 5.0));
    }
}
