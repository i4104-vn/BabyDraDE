pub(super) use crate::adapters::inbound::compositor::modules::window::state_data::lock_window_state;
pub(super) use crate::adapters::inbound::compositor::modules::window::windows::{
    default_position, maximize_target, restore_target,
};
pub(super) use crate::domain::window::geometry;
pub(super) use crate::{
    adapters::inbound::compositor::app::state::BabydraState,
    adapters::inbound::compositor::modules::window::ops::{
        cancel_minimizing_animation, is_window_exiting, start_window_minimizing,
        start_window_restoring, start_window_transition,
    },
};
pub(super) use smithay::{
    desktop::Window,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::protocol::{wl_output::WlOutput, wl_surface::WlSurface},
    },
    utils::{Logical, Point, Rectangle, Size, SERIAL_COUNTER},
};

pub(super) fn to_pure_point(point: Point<i32, Logical>) -> geometry::Point<i32> {
    geometry::Point::from((point.x, point.y))
}

pub(super) fn to_pure_size(size: Size<i32, Logical>) -> geometry::Size<i32> {
    geometry::Size::from((size.w, size.h))
}

pub(super) fn to_pure_rect(rect: Rectangle<i32, Logical>) -> geometry::Rectangle<i32> {
    geometry::Rectangle::new(to_pure_point(rect.loc), to_pure_size(rect.size))
}

pub(super) fn to_smithay_point(point: geometry::Point<i32>) -> Point<i32, Logical> {
    Point::from((point.x, point.y))
}

pub(super) fn to_smithay_size(size: geometry::Size<i32>) -> Size<i32, Logical> {
    Size::from((size.w, size.h))
}

pub(super) fn to_smithay_rect(rect: geometry::Rectangle<i32>) -> Rectangle<i32, Logical> {
    Rectangle::new(to_smithay_point(rect.loc), to_smithay_size(rect.size))
}

pub(super) fn default_smithay_position() -> Point<i32, Logical> {
    to_smithay_point(default_position())
}

pub(super) fn smithay_restore_target(
    saved: Option<(Point<i32, Logical>, Size<i32, Logical>)>,
    current_size: Size<i32, Logical>,
) -> (Point<i32, Logical>, Size<i32, Logical>) {
    let (loc, size) = restore_target(
        saved.map(|(loc, size)| (to_pure_point(loc), to_pure_size(size))),
        to_pure_size(current_size),
    );
    (to_smithay_point(loc), to_smithay_size(size))
}
