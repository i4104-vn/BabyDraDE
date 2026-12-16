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
            let y = loc.y as f64;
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
    let x = loc.x as f64;
    let y = loc.y as f64;
    let top_y = if has_ssd && !maximized {
        y - common::TITLEBAR_HEIGHT as f64
    } else {
        y
    };
    let total_h = if has_ssd && !maximized {
        geo.size.h as f64 + common::TITLEBAR_HEIGHT as f64
    } else {
        geo.size.h as f64
    };
    Some((x, top_y, geo.size.w as f64, total_h, has_ssd))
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
mod tests {
    use super::{edge_at, is_inside_frame, is_inside_titlebar};
    use common::BORDER_MARGIN;
    use smithay::{
        reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge,
        utils::{Logical, Point},
    };

    fn pt(x: f64, y: f64) -> Point<f64, Logical> {
        (x, y).into()
    }

    #[test]
    fn edge_at_detects_bands_inside_the_frame() {
        assert_eq!(
            edge_at(pt(104.0, 300.0), 100.0, 100.0, 400.0, 300.0),
            Some(ResizeEdge::Left)
        );
        assert_eq!(
            edge_at(pt(496.0, 300.0), 100.0, 100.0, 400.0, 300.0),
            Some(ResizeEdge::Right)
        );
        assert_eq!(
            edge_at(pt(300.0, 104.0), 100.0, 100.0, 400.0, 300.0),
            Some(ResizeEdge::Top)
        );
        assert_eq!(
            edge_at(pt(300.0, 396.0), 100.0, 100.0, 400.0, 300.0),
            Some(ResizeEdge::Bottom)
        );
        assert_eq!(
            edge_at(pt(104.0, 104.0), 100.0, 100.0, 400.0, 300.0),
            Some(ResizeEdge::TopLeft)
        );
    }

    #[test]
    fn edge_at_detects_bands_in_the_margin_outside_the_frame() {
        let outside_left = pt(100.0 - BORDER_MARGIN + 1.0, 300.0);
        assert_eq!(
            edge_at(outside_left, 100.0, 100.0, 400.0, 300.0),
            Some(ResizeEdge::Left)
        );
        assert!(!is_inside_frame(outside_left, 100.0, 100.0, 400.0, 300.0));
    }

    #[test]
    fn edge_at_rejects_interior_and_points_beyond_the_margin() {
        assert_eq!(edge_at(pt(300.0, 250.0), 100.0, 100.0, 400.0, 300.0), None);
        assert_eq!(
            edge_at(
                pt(100.0 - BORDER_MARGIN - 1.0, 300.0),
                100.0,
                100.0,
                400.0,
                300.0
            ),
            None
        );
        assert_eq!(
            edge_at(
                pt(300.0, 100.0 + 300.0 + BORDER_MARGIN + 1.0),
                100.0,
                100.0,
                400.0,
                300.0
            ),
            None
        );
    }

    #[test]
    fn titlebar_area_takes_precedence_over_resize_edges() {
        assert!(is_inside_titlebar(
            pt(104.0, 104.0),
            100.0,
            100.0,
            400.0,
            134.0
        ));
        assert!(is_inside_titlebar(
            pt(496.0, 110.0),
            100.0,
            100.0,
            400.0,
            134.0
        ));
        assert!(is_inside_titlebar(
            pt(300.0, 101.0),
            100.0,
            100.0,
            400.0,
            134.0
        ));
        assert!(!is_inside_titlebar(
            pt(300.0, 134.0),
            100.0,
            100.0,
            400.0,
            134.0
        ));
        assert!(!is_inside_titlebar(
            pt(99.0, 110.0),
            100.0,
            100.0,
            400.0,
            134.0
        ));
        assert!(!is_inside_titlebar(
            pt(300.0, 99.0),
            100.0,
            100.0,
            400.0,
            134.0
        ));
    }

    #[test]
    fn is_inside_frame_includes_the_frame_boundary() {
        assert!(is_inside_frame(
            pt(100.0, 100.0),
            100.0,
            100.0,
            400.0,
            300.0
        ));
        assert!(is_inside_frame(
            pt(500.0, 400.0),
            100.0,
            100.0,
            400.0,
            300.0
        ));
        assert!(!is_inside_frame(
            pt(99.0, 250.0),
            100.0,
            100.0,
            400.0,
            300.0
        ));
        assert!(!is_inside_frame(
            pt(300.0, 401.0),
            100.0,
            100.0,
            400.0,
            300.0
        ));
    }
}
