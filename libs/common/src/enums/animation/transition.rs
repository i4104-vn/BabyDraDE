#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlideDirection {
    Down,
    Up,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VisibilityAfter {
    #[default]
    Keep,
    Hide,
}

impl VisibilityAfter {
    #[inline]
    pub const fn hides(self) -> bool {
        matches!(self, Self::Hide)
    }
}

impl SlideDirection {
    #[must_use]
    pub fn offset(self, distance_px: i32) -> (f64, f64) {
        let distance = f64::from(distance_px.max(0));
        match self {
            Self::Down => (0.0, -distance),
            Self::Up => (0.0, distance),
            Self::Right => (-distance, 0.0),
            Self::Left => (distance, 0.0),
        }
    }
}
