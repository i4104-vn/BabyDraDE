use common::constants::screenshot::{MIN_SHAPE_SIZE, SEGMENT_HIT_PAD, SHAPE_HIT_PAD};
use common::enums::Drawing;

pub(crate) fn drawing_hit_test(drawing: &Drawing, px: f64, py: f64) -> bool {
    match drawing {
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

pub(super) fn is_shape_sized(w: f64, h: f64) -> bool {
    w > MIN_SHAPE_SIZE && h > MIN_SHAPE_SIZE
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

fn distance_to_segment(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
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
