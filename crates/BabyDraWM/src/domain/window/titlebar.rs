use crate::domain::window::geometry::Point;
use common::enums::WindowPlacementMode;
use common::{
    Action, CORNER_RADIUS, TITLEBAR_BUTTON_RADIUS, TITLEBAR_BUTTON_SPACING, TITLEBAR_CLOSE_INSET,
    TITLEBAR_HEIGHT,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FrameInput {
    pub(crate) location: Point<i32>,
    pub(crate) width: f64,
    pub(crate) maximized: bool,
    pub(crate) server_side_decoration: bool,
    pub(crate) fullscreen: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TitlebarButton {
    pub(crate) action: Action,
    pub(crate) center: Point<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TitlebarLayout {
    pub(crate) height: i32,
    pub(crate) button_radius: f64,
    pub(crate) corner_radius: f64,
    pub(crate) buttons: [TitlebarButton; 3],
}

impl TitlebarLayout {
    pub(crate) fn new(width: f64) -> Self {
        let cy = f64::from(TITLEBAR_HEIGHT) / 2.0;
        let close_x = width - TITLEBAR_CLOSE_INSET;
        let max_x = close_x - TITLEBAR_BUTTON_SPACING;
        let min_x = max_x - TITLEBAR_BUTTON_SPACING;

        Self {
            height: TITLEBAR_HEIGHT,
            button_radius: TITLEBAR_BUTTON_RADIUS,
            corner_radius: CORNER_RADIUS,
            buttons: [
                TitlebarButton {
                    action: Action::Close,
                    center: Point::from((close_x, cy)),
                },
                TitlebarButton {
                    action: Action::Maximize,
                    center: Point::from((max_x, cy)),
                },
                TitlebarButton {
                    action: Action::Minimize,
                    center: Point::from((min_x, cy)),
                },
            ],
        }
    }

    pub(crate) fn button(&self, action: Action) -> Point<f64> {
        self.buttons
            .iter()
            .find(|button| button.action == action)
            .map(|button| button.center)
            .unwrap_or_default()
    }

    pub(crate) fn frame_y(&self, location: Point<i32>, placement: WindowPlacementMode) -> f64 {
        match placement {
            WindowPlacementMode::Maximized => f64::from(location.y),
            WindowPlacementMode::Floating => f64::from(location.y) - f64::from(self.height),
        }
    }

    pub(crate) fn hit_test(
        &self,
        location: Point<i32>,
        width: f64,
        placement: WindowPlacementMode,
        point: Point<f64>,
    ) -> Option<Action> {
        let maximized = placement == WindowPlacementMode::Maximized;
        let (y_min, y_max) = if maximized {
            (
                f64::from(location.y),
                f64::from(location.y) + f64::from(self.height),
            )
        } else {
            (
                f64::from(location.y) - f64::from(self.height),
                f64::from(location.y),
            )
        };

        if point.x < f64::from(location.x)
            || point.x >= f64::from(location.x) + width
            || point.y < y_min
            || point.y >= y_max
            || (!maximized && self.outside_rounded_corner(location, width, y_min, point))
        {
            return None;
        }

        for button in &self.buttons {
            let x = f64::from(location.x) + button.center.x;
            if (point.x - x).abs() <= self.button_radius {
                return Some(button.action);
            }
        }
        Some(Action::Move)
    }

    fn outside_rounded_corner(
        &self,
        location: Point<i32>,
        width: f64,
        y_min: f64,
        point: Point<f64>,
    ) -> bool {
        let center_x = if point.x < f64::from(location.x) + self.corner_radius {
            f64::from(location.x) + self.corner_radius
        } else if point.x > f64::from(location.x) + width - self.corner_radius {
            f64::from(location.x) + width - self.corner_radius
        } else {
            return false;
        };
        point.y < y_min + self.corner_radius
            && (point.x - center_x).powi(2) + (point.y - (y_min + self.corner_radius)).powi(2)
                > self.corner_radius.powi(2)
    }
}

pub(crate) fn hit_test(frame: FrameInput, point: Point<f64>) -> Option<Action> {
    if !frame.server_side_decoration || frame.fullscreen {
        return None;
    }
    let placement = if frame.maximized {
        WindowPlacementMode::Maximized
    } else {
        WindowPlacementMode::Floating
    };
    TitlebarLayout::new(frame.width).hit_test(frame.location, frame.width, placement, point)
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::Action;

    #[test]
    fn layouts_share_button_positions() {
        let layout = TitlebarLayout::new(800.0);
        let close = layout.button(Action::Close);
        let max = layout.button(Action::Maximize);
        let min = layout.button(Action::Minimize);
        assert_eq!(close.x - max.x, 24.0);
        assert_eq!(max.x - min.x, 24.0);
        assert_eq!(close.y, max.y);
        assert_eq!(max.y, min.y);
    }

    #[test]
    fn hit_test_matches_layout_buttons() {
        let frame = FrameInput {
            location: Point::from((100, 200)),
            width: 800.0,
            maximized: false,
            server_side_decoration: true,
            fullscreen: false,
        };
        let close = TitlebarLayout::new(frame.width).button(Action::Close);
        let point = Point::from((f64::from(frame.location.x) + close.x, 180.0));
        assert_eq!(hit_test(frame, point), Some(Action::Close));
    }

    #[test]
    fn client_decorations_and_fullscreen_have_no_frame() {
        let mut frame = FrameInput {
            location: Point::from((0, 0)),
            width: 800.0,
            maximized: false,
            server_side_decoration: false,
            fullscreen: false,
        };
        assert_eq!(hit_test(frame, Point::from((750.0, 10.0))), None);
        frame.server_side_decoration = true;
        frame.fullscreen = true;
        assert_eq!(hit_test(frame, Point::from((750.0, 10.0))), None);
    }
}
