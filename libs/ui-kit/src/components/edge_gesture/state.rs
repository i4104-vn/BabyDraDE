use super::layout::{
    compute_depth, EdgeGestureShape, EdgeGestureSide, DEFAULT_EDGE_GESTURE_LENGTH,
    DEFAULT_EDGE_GESTURE_MAX_DEPTH,
};

#[derive(Debug, Clone, PartialEq)]
pub struct EdgeGestureState {
    pub active: bool,
    pub side: EdgeGestureSide,
    pub edge_pos: f64,
    pub start_pos: (f64, f64),
    pub current_pos: (f64, f64),
    pub threshold: f64,
    pub length: f64,
    pub max_depth: f64,
}

impl Default for EdgeGestureState {
    fn default() -> Self {
        Self::new()
    }
}

impl EdgeGestureState {
    #[must_use]
    pub fn new() -> Self {
        Self {
            active: false,
            side: EdgeGestureSide::Left,
            edge_pos: 0.0,
            start_pos: (0.0, 0.0),
            current_pos: (0.0, 0.0),
            threshold: 120.0,
            length: DEFAULT_EDGE_GESTURE_LENGTH,
            max_depth: DEFAULT_EDGE_GESTURE_MAX_DEPTH,
        }
    }

    pub fn start(
        &mut self,
        side: EdgeGestureSide,
        edge_pos: f64,
        start: (f64, f64),
        threshold: f64,
    ) {
        self.active = true;
        self.side = side;
        self.edge_pos = edge_pos;
        self.start_pos = start;
        self.current_pos = start;
        self.threshold = threshold.max(1.0);
    }

    pub fn update(&mut self, current: (f64, f64)) {
        if self.active {
            self.current_pos = current;
        }
    }

    pub fn finish(&mut self) {
        self.active = false;
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active
    }

    #[must_use]
    pub fn pull_distance(&self) -> f64 {
        if !self.active {
            return 0.0;
        }
        match self.side {
            EdgeGestureSide::Left => (self.current_pos.0 - self.start_pos.0).max(0.0),
            EdgeGestureSide::Right => (self.start_pos.0 - self.current_pos.0).max(0.0),
            EdgeGestureSide::Top => (self.current_pos.1 - self.start_pos.1).max(0.0),
            EdgeGestureSide::Bottom => (self.start_pos.1 - self.current_pos.1).max(0.0),
        }
    }

    #[must_use]
    pub fn progress(&self) -> f64 {
        if !self.active || self.threshold <= 0.0 {
            0.0
        } else {
            self.pull_distance() / self.threshold
        }
    }

    #[must_use]
    pub fn is_triggered(&self) -> bool {
        self.progress() >= 1.0
    }

    #[must_use]
    pub fn shape(&self) -> Option<EdgeGestureShape> {
        if !self.active {
            return None;
        }
        let pull = self.pull_distance();
        if pull <= 0.0 {
            return None;
        }

        let center = match self.side {
            EdgeGestureSide::Left | EdgeGestureSide::Right => self.current_pos.1,
            EdgeGestureSide::Top | EdgeGestureSide::Bottom => self.current_pos.0,
        };

        let depth = compute_depth(pull, self.threshold, self.max_depth);
        let progress = self.progress();

        Some(EdgeGestureShape {
            side: self.side,
            edge_pos: self.edge_pos,
            center,
            length: self.length,
            depth,
            progress,
        })
    }
}
