
use crate::shared::types::geometry::{Point, Rectangle, Size};

pub(crate) fn default_position() -> Point<i32> {
    Point::from((48, 48))
}

pub(crate) fn maximize_target(
    output: Rectangle<i32>,
    non_exclusive: Rectangle<i32>,
) -> Rectangle<i32> {
    Rectangle::new(output.loc + non_exclusive.loc, non_exclusive.size)
}

pub(crate) fn restore_target(
    saved: Option<(Point<i32>, Size<i32>)>,
    current_size: Size<i32>,
) -> (Point<i32>, Size<i32>) {
    saved.unwrap_or((default_position(), current_size))
}

pub(crate) use crate::modules::window::models::windows::WindowAction;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maximize_uses_the_non_exclusive_area_inside_the_output() {
        let output = Rectangle::new(Point::from((100, 50)), Size::from((1920, 1080)));
        let usable = Rectangle::new(Point::from((0, 40)), Size::from((1920, 1000)));
        assert_eq!(
            maximize_target(output, usable),
            Rectangle::new(Point::from((100, 90)), Size::from((1920, 1000)))
        );
    }

    #[test]
    fn restore_prefers_saved_geometry_and_falls_back_to_current_size() {
        let current = Size::from((640, 480));
        let saved_loc = Point::from((10, 20));
        let saved_size = Size::from((800, 600));
        assert_eq!(
            restore_target(Some((saved_loc, saved_size)), current),
            (saved_loc, saved_size)
        );
        assert_eq!(
            restore_target(None, current),
            (Point::from((48, 48)), current)
        );
    }
}
