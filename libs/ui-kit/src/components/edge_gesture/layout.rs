pub const DEFAULT_EDGE_GESTURE_LENGTH: f64 = 150.0;
pub const DEFAULT_EDGE_GESTURE_MAX_DEPTH: f64 = 46.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeGestureSide {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeGestureShape {
    pub side: EdgeGestureSide,
    pub edge_pos: f64,
    pub center: f64,
    pub length: f64,
    pub depth: f64,
    pub progress: f64,
}

impl EdgeGestureShape {
    #[must_use]
    pub fn new(
        side: EdgeGestureSide,
        edge_pos: f64,
        center: f64,
        pull_distance: f64,
        threshold: f64,
    ) -> Self {
        let depth = compute_depth(pull_distance, threshold, DEFAULT_EDGE_GESTURE_MAX_DEPTH);
        let progress = if threshold > 0.0 {
            (pull_distance / threshold).max(0.0)
        } else {
            0.0
        };
        Self {
            side,
            edge_pos,
            center,
            length: DEFAULT_EDGE_GESTURE_LENGTH,
            depth,
            progress,
        }
    }

    #[must_use]
    pub fn bounding_box(&self) -> (f64, f64, f64, f64) {
        let pad = 6.0;
        let half_len = self.length / 2.0 + pad;
        let d = self.depth + pad;
        match self.side {
            EdgeGestureSide::Left => (
                self.edge_pos - pad,
                self.center - half_len,
                d + pad,
                half_len * 2.0,
            ),
            EdgeGestureSide::Right => (
                self.edge_pos - d,
                self.center - half_len,
                d + pad,
                half_len * 2.0,
            ),
            EdgeGestureSide::Top => (
                self.center - half_len,
                self.edge_pos - pad,
                half_len * 2.0,
                d + pad,
            ),
            EdgeGestureSide::Bottom => (
                self.center - half_len,
                self.edge_pos - d,
                half_len * 2.0,
                d + pad,
            ),
        }
    }

    #[must_use]
    pub fn overlay_region(
        &self,
        scale: (f64, f64),
        screen_w: i32,
        screen_h: i32,
    ) -> (i32, i32, i32, i32) {
        let (bx, by, bw, bh) = self.bounding_box();
        let x0 = (bx * scale.0).floor().clamp(0.0, f64::from(screen_w)) as i32;
        let y0 = (by * scale.1).floor().clamp(0.0, f64::from(screen_h)) as i32;
        let x1 = ((bx + bw) * scale.0).ceil().clamp(0.0, f64::from(screen_w)) as i32;
        let y1 = ((by + bh) * scale.1).ceil().clamp(0.0, f64::from(screen_h)) as i32;
        let width = (x1 - x0).max(1);
        let height = (y1 - y0).max(1);
        (x0, y0, width, height)
    }
}

#[must_use]
pub fn compute_depth(pull_distance: f64, threshold: f64, max_depth: f64) -> f64 {
    if pull_distance <= 0.0 || threshold <= 0.0 || max_depth <= 0.0 {
        return 0.0;
    }
    let ratio = (pull_distance / threshold).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - ratio) * (1.0 - ratio);
    let base = max_depth * eased;
    if pull_distance > threshold {
        let extra = (pull_distance - threshold) * 0.12;
        (base + extra).min(max_depth * 1.25)
    } else {
        base
    }
}
