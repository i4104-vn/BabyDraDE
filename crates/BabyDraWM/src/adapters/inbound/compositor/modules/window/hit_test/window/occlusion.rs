use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::window::ops::is_window_exiting;
use smithay::{
    desktop::{Window, WindowSurfaceType},
    utils::{Logical, Point},
};

impl BabydraState {
    pub(super) fn is_occluded(&self, window: &Window, point: Point<f64, Logical>) -> bool {
        for other in self.windows.space.elements().rev() {
            if other == window {
                return false;
            }
            if is_window_exiting(other) {
                continue;
            }
            let Some(location) = self.windows.space.element_location(other) else {
                continue;
            };
            let render_location = location - other.geometry().loc;
            if other
                .surface_under(point - render_location.to_f64(), WindowSurfaceType::ALL)
                .is_some()
            {
                return true;
            }
        }
        false
    }
}
