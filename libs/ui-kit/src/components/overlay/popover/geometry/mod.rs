//! Screen-edge fitting helpers for overlays.

mod apply;
mod fit;
#[cfg(test)]
mod tests;
mod types;
mod widget;

pub use apply::{
    fit_popover, fit_popover_at_point, fit_popover_below, fit_popover_default,
    fit_popover_with_policy, popup_fit, popup_fit_below,
};
pub use fit::{
    clamp_to_bounds, fit_rect, fit_rect_with_policy, flip_position, native_rect_for,
    offset_for_rect, pointing_rect_for, popover_rect_from_pointing, rect_for_position,
};
pub use types::{CrossAlign, FitPolicy, PopoverFit, ScreenRect, ANCHOR_GAP, EDGE_MARGIN};
pub use widget::{max_popover_height, max_popover_width, monitor_rect_for, widget_rect};
