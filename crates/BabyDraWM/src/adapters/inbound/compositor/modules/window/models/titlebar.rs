use crate::adapters::inbound::compositor::modules::window::titlebar::paint::to_pure_location;
use crate::domain::window::titlebar::TitlebarLayout;
use common::constants::{TITLEBAR_BUTTON_RADIUS, TITLEBAR_HEIGHT};
use common::Action;
use smithay::utils::{Logical, Point};

pub(crate) struct PaintStyle {
    pub(crate) color: [f64; 3],
    pub(crate) should_blur: bool,
    pub(crate) opacity: f32,
    pub(crate) maximized: bool,
}

pub(crate) struct Controls {
    pub(crate) close_x: f64,
    pub(crate) max_x: f64,
    pub(crate) min_x: f64,
    pub(crate) cy: f64,
    pub(crate) hovered_button: Option<Action>,
    pub(crate) in_cluster: bool,
}

impl Controls {
    pub(crate) fn new(
        layout: &TitlebarLayout,
        location: Point<i32, Logical>,
        pointer: Point<f64, Logical>,
        maximized: bool,
    ) -> Self {
        let cy = layout.button(Action::Close).y;
        let close_x = layout.button(Action::Close).x;
        let max_x = layout.button(Action::Maximize).x;
        let min_x = layout.button(Action::Minimize).x;

        let placement = if maximized {
            common::enums::WindowPlacementMode::Maximized
        } else {
            common::enums::WindowPlacementMode::Floating
        };
        let frame_y = layout.frame_y(to_pure_location(location), placement);
        let local_pointer =
            Point::<f64, Logical>::from((pointer.x - f64::from(location.x), pointer.y - frame_y));

        let in_cluster = local_pointer.x >= (min_x - TITLEBAR_BUTTON_RADIUS)
            && local_pointer.x <= (close_x + TITLEBAR_BUTTON_RADIUS)
            && local_pointer.y >= 0.0
            && local_pointer.y <= f64::from(TITLEBAR_HEIGHT);

        let hovered_button = [
            (Action::Close, close_x),
            (Action::Maximize, max_x),
            (Action::Minimize, min_x),
        ]
        .into_iter()
        .find_map(|(action, bx)| {
            ((local_pointer.x - bx).hypot(local_pointer.y - cy) <= TITLEBAR_BUTTON_RADIUS)
                .then_some(action)
        });

        Self {
            close_x,
            max_x,
            min_x,
            cy,
            hovered_button,
            in_cluster,
        }
    }
}
