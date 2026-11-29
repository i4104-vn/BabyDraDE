use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VisibilityAfter {
    #[default]
    Keep,
    Hide,
}

impl VisibilityAfter {
    pub(crate) fn hides(self) -> bool {
        matches!(self, Self::Hide)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenerationToken(u64);

impl GenerationToken {
    pub fn new(value: u64) -> Self {
        Self(value)
    }
}

#[derive(Clone)]
pub struct AnimationGeneration(Rc<Cell<u64>>);

impl Default for AnimationGeneration {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimationGeneration {
    pub fn new() -> Self {
        Self(Rc::new(Cell::new(0)))
    }

    pub fn advance(&self) -> GenerationToken {
        let next = self.0.get().wrapping_add(1);
        self.0.set(next);
        GenerationToken(next)
    }

    pub fn is_current(&self, token: GenerationToken) -> bool {
        self.0.get() == token.0
    }

    pub(crate) fn from_cell(cell: Rc<Cell<u64>>) -> Self {
        Self(cell)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlideDirection {
    Down,
    Up,
    Left,
    Right,
}

#[derive(Clone)]
pub(crate) struct SlideContext {
    pub(crate) direction: SlideDirection,
    pub(crate) distance_px: i32,
    pub(crate) duration_ms: u64,
    pub(crate) visibility: VisibilityAfter,
    pub(crate) cancellation: Option<(AnimationGeneration, GenerationToken)>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SlideMargins {
    pub(crate) top: i32,
    pub(crate) bottom: i32,
    pub(crate) start: i32,
    pub(crate) end: i32,
}

impl SlideMargins {
    pub(crate) fn from_widget(widget: &gtk4::Widget) -> Self {
        Self {
            top: widget.margin_top(),
            bottom: widget.margin_bottom(),
            start: widget.margin_start(),
            end: widget.margin_end(),
        }
    }
}

pub(crate) fn start_margin(original: i32, distance: i32) -> i32 {
    (original - distance).max(0)
}

pub(crate) fn entering_margin(original: i32, distance: i32, eased: f64) -> i32 {
    (original - distance + (distance as f64 * eased) as i32).max(0)
}

pub(crate) fn exiting_margin(original: i32, distance: i32, eased: f64) -> i32 {
    (original - (distance as f64 * eased) as i32).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entering_margin_reaches_rest_at_full_progress() {
        assert_eq!(entering_margin(40, 30, 1.0), 40);
        assert_eq!(entering_margin(40, 30, 0.0), start_margin(40, 30));
    }

    #[test]
    fn margins_never_become_negative_on_large_distances() {
        assert_eq!(start_margin(10, 50), 0);
        assert_eq!(entering_margin(10, 50, 0.5), 0);
        assert_eq!(entering_margin(10, 50, 1.0), 10);
        assert_eq!(exiting_margin(10, 50, 0.5), 0);
    }

    #[test]
    fn exiting_margin_decreases_monotonically() {
        let mut previous = i32::MAX;
        for step in 0..=10 {
            let margin = exiting_margin(100, 40, step as f64 / 10.0);
            assert!(margin <= previous);
            previous = margin;
        }
        assert_eq!(previous, 60);
    }

    #[test]
    fn superseded_generations_are_detected() {
        let generation = AnimationGeneration::new();
        let first = generation.advance();
        assert!(generation.is_current(first));
        let second = generation.advance();
        assert!(!generation.is_current(first));
        assert!(generation.is_current(second));
    }
}
