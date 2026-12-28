use crate::domain::window::geometry;
use crate::domain::window::titlebar::{self, FrameInput};
use common::Action;
use smithay::{
    desktop::Window,
    reexports::wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State,
    utils::{Logical, Point},
};

pub(crate) fn frame_input(window: &Window, location: Point<i32, Logical>) -> Option<FrameInput> {
    let state = window.toplevel()?.current_state();
    Some(FrameInput {
        location: geometry::Point::from((location.x, location.y)),
        width: f64::from(window.geometry().size.w),
        maximized: state.states.contains(State::Maximized),
        server_side_decoration: state.decoration_mode == Some(Mode::ServerSide),
        fullscreen: state.states.contains(State::Fullscreen),
    })
}

pub(crate) fn hit_test(
    window: &Window,
    location: Point<i32, Logical>,
    point: Point<f64, Logical>,
) -> Option<Action> {
    titlebar::hit_test(
        frame_input(window, location)?,
        geometry::Point::from((point.x, point.y)),
    )
}
