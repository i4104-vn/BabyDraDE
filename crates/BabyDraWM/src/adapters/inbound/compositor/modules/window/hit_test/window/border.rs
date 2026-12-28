use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::window::ops::is_window_exiting;
use common::BORDER_MARGIN;
use smithay::{
    desktop::Window,
    reexports::wayland_protocols::xdg::{
        decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode,
        shell::server::xdg_toplevel::{ResizeEdge, State},
    },
    utils::{Logical, Point},
    wayland::shell::wlr_layer::Layer,
};

impl BabydraState {
    pub(crate) fn window_border_under(
        &self,
        point: Point<f64, Logical>,
    ) -> Option<(Window, Point<i32, Logical>, ResizeEdge)> {
        if let Some(layer) = self.layer_under(point) {
            if matches!(layer, Layer::Overlay | Layer::Top) {
                return None;
            }
        }

        for window in self.windows.space.elements().rev() {
            if is_window_exiting(window) {
                continue;
            }

            let Some(toplevel) = window.toplevel() else {
                continue;
            };
            let current_state = toplevel.current_state();

            if current_state.states.contains(State::Maximized)
                || current_state.states.contains(State::Fullscreen)
            {
                continue;
            }

            let Some(loc) = self.windows.space.element_location(window) else {
                continue;
            };
            let y = f64::from(loc.y);
            let Some((x, top_y, w, total_h, has_ssd)) = frame_bounds(window, loc) else {
                continue;
            };

            if point.x < x - BORDER_MARGIN
                || point.x > x + w + BORDER_MARGIN
                || point.y < top_y - BORDER_MARGIN
                || point.y > top_y + total_h + BORDER_MARGIN
            {
                continue;
            }

            if has_ssd && is_inside_titlebar(point, x, top_y, w, y) {
                continue;
            }

            let Some(edge) = edge_at(point, x, top_y, w, total_h) else {
                continue;
            };

            if !is_inside_frame(point, x, top_y, w, total_h)
                && self
                    .window_under(point)
                    .is_some_and(|(under, _)| under != *window)
            {
                continue;
            }

            if self.is_occluded(window, point) || self.is_frame_occluded(window, point) {
                continue;
            }

            return Some((window.clone(), loc, edge));
        }

        None
    }

    fn is_frame_occluded(&self, window: &Window, point: Point<f64, Logical>) -> bool {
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
            let Some((x, top_y, w, total_h, _)) = frame_bounds(other, location) else {
                continue;
            };
            if is_inside_frame(point, x, top_y, w, total_h) {
                return true;
            }
        }
        false
    }
}

fn frame_bounds(window: &Window, loc: Point<i32, Logical>) -> Option<(f64, f64, f64, f64, bool)> {
    let toplevel = window.toplevel()?;
    let state = toplevel.current_state();
    let geo = window.geometry();
    let has_ssd = state.decoration_mode == Some(Mode::ServerSide);
    let maximized = state.states.contains(State::Maximized);
    let x = f64::from(loc.x);
    let y = f64::from(loc.y);
    let top_y = if has_ssd && !maximized {
        y - f64::from(common::TITLEBAR_HEIGHT)
    } else {
        y
    };
    let total_h = if has_ssd && !maximized {
        f64::from(geo.size.h) + f64::from(common::TITLEBAR_HEIGHT)
    } else {
        f64::from(geo.size.h)
    };
    Some((x, top_y, f64::from(geo.size.w), total_h, has_ssd))
}

fn edge_at(
    point: Point<f64, Logical>,
    x: f64,
    top_y: f64,
    w: f64,
    total_h: f64,
) -> Option<ResizeEdge> {
    if point.x < x - BORDER_MARGIN
        || point.x > x + w + BORDER_MARGIN
        || point.y < top_y - BORDER_MARGIN
        || point.y > top_y + total_h + BORDER_MARGIN
    {
        return None;
    }

    let on_left = point.x <= x + BORDER_MARGIN;
    let on_right = point.x >= x + w - BORDER_MARGIN;
    let on_top = point.y <= top_y + BORDER_MARGIN;
    let on_bottom = point.y >= top_y + total_h - BORDER_MARGIN;

    match (on_left, on_right, on_top, on_bottom) {
        (true, _, true, _) => Some(ResizeEdge::TopLeft),
        (_, true, true, _) => Some(ResizeEdge::TopRight),
        (true, _, _, true) => Some(ResizeEdge::BottomLeft),
        (_, true, _, true) => Some(ResizeEdge::BottomRight),
        (true, _, _, _) => Some(ResizeEdge::Left),
        (_, true, _, _) => Some(ResizeEdge::Right),
        (_, _, true, _) => Some(ResizeEdge::Top),
        (_, _, _, true) => Some(ResizeEdge::Bottom),
        _ => None,
    }
}

fn is_inside_frame(point: Point<f64, Logical>, x: f64, top_y: f64, w: f64, total_h: f64) -> bool {
    point.x >= x && point.x <= x + w && point.y >= top_y && point.y <= top_y + total_h
}

fn is_inside_titlebar(
    point: Point<f64, Logical>,
    x: f64,
    top_y: f64,
    w: f64,
    surface_y: f64,
) -> bool {
    point.x >= x && point.x <= x + w && point.y >= top_y && point.y < surface_y
}

#[cfg(test)]
#[path = "border_tests.rs"]
mod tests;
