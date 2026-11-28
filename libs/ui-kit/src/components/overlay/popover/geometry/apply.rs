use gtk4::prelude::*;
use gtk4::{Popover, PositionType, Widget};

use super::widget::{popover_size, widget_origin};
use super::{
    fit_rect_with_policy, monitor_rect_for, native_rect_for, offset_for_rect, widget_rect,
    CrossAlign, FitPolicy, PopoverFit, ScreenRect,
};

/// Shifts GTK's native placement onto the fitted rectangle.
///
/// Only the position and the offset are written. Setting `halign`/`valign` or
/// a pointing rectangle here would override GTK's own placement, which is
/// already correct relative to the parent widget.
fn apply_offset(popover: &Popover, position: PositionType, native: ScreenRect, target: ScreenRect) {
    popover.set_position(position);
    let (dx, dy) = offset_for_rect(native, target);
    popover.set_offset(dx, dy);
}

/// Applies a computed rectangle by shifting GTK's native placement.
///
/// `set_pointing_to(None)` restores GTK's default behaviour of using the
/// parent widget's allocated bounds; a stale pointing rect (or one rebuilt
/// from `widget_origin()`) can put the popup at the window's top-left corner
/// when the translation to the root is unreliable.
fn apply_fit(
    anchor: &Widget,
    popover: &Popover,
    position: PositionType,
    size: (i32, i32),
    rect: ScreenRect,
) {
    popover.set_pointing_to(None);
    apply_offset(
        popover,
        position,
        native_rect_for(widget_rect(anchor), position, size),
        rect,
    );
}

/// Fits `popover` into the monitor containing its parent/anchor widget.
///
/// Call this before `popover.popup()` (after setting its child, so it can be
/// measured). GTK keeps its native placement relative to the parent widget;
/// only the popover's position and offset are updated so it lands on the
/// computed, on-screen rectangle. Returns `None` when no display/monitor is
/// available, leaving the popover untouched for backwards compatibility.
pub fn fit_popover_with_policy(
    popover: &Popover,
    preferred: PositionType,
    cross: CrossAlign,
    margin: i32,
    gap: i32,
    policy: FitPolicy,
) -> Option<PopoverFit> {
    let anchor = popover.parent()?;
    let bounds = monitor_rect_for(&anchor)?;

    let anchor_rect = widget_rect(&anchor);
    let size = popover_size(popover);
    let (position, rect) = fit_rect_with_policy(
        anchor_rect,
        preferred,
        size,
        bounds,
        margin,
        gap,
        cross,
        policy,
    );

    apply_fit(&anchor, popover, position, size, rect);
    Some(PopoverFit { position, rect })
}

/// Fits `popover` around an explicit pointing rectangle expressed in the
/// parent widget's coordinate space (e.g. a right-click at pointer position).
///
/// The caller's pointing rectangle (set with `set_pointing_to`) is left
/// untouched: GTK already places the popup around it. Just like the
/// widget-anchored path, only an offset is applied to keep the result on
/// screen.
pub fn fit_popover_at_point(
    popover: &Popover,
    point: ScreenRect,
    preferred: PositionType,
    cross: CrossAlign,
    margin: i32,
    gap: i32,
    policy: FitPolicy,
) -> Option<PopoverFit> {
    let parent = popover.parent()?;
    let bounds = monitor_rect_for(&parent)?;
    let (origin_x, origin_y) = widget_origin(&parent);
    let anchor = ScreenRect::new(
        point.x.saturating_add(origin_x),
        point.y.saturating_add(origin_y),
        point.width.max(1),
        point.height.max(1),
    );

    let size = popover_size(popover);
    let (position, rect) =
        fit_rect_with_policy(anchor, preferred, size, bounds, margin, gap, cross, policy);

    // `point` is in parent-widget coordinates; GTK's native placement is
    // measured there too, so convert it to the toplevel space used by `rect`.
    let native = native_rect_for(point, position, size);
    let native = ScreenRect::new(
        native.x.saturating_add(origin_x),
        native.y.saturating_add(origin_y),
        native.width,
        native.height,
    );
    apply_offset(popover, position, native, rect);
    Some(PopoverFit { position, rect })
}

/// Fits `popover` with flipping enabled (generic dialogs/menus).
pub fn fit_popover(
    popover: &Popover,
    preferred: PositionType,
    cross: CrossAlign,
    margin: i32,
    gap: i32,
) -> Option<PopoverFit> {
    fit_popover_with_policy(popover, preferred, cross, margin, gap, FitPolicy::Flip)
}

/// Convenience wrapper using the shared edge margin and anchor gap.
pub fn fit_popover_default(popover: &Popover, preferred: PositionType) -> Option<PopoverFit> {
    popover.set_position(preferred);
    popover.set_offset(0, 8);
    None
}

/// Fits `popover` strictly below its parent anchor with fixed left-alignment.
pub fn fit_popover_below(popover: &Popover) -> Option<PopoverFit> {
    popover.set_position(PositionType::Bottom);
    popover.set_halign(gtk4::Align::Start);
    popover.set_offset(0, 8);
    None
}

/// Fits `popover` into its monitor and presents it.
pub fn popup_fit(popover: &Popover, preferred: PositionType) {
    popover.set_position(preferred);
    popover.set_offset(0, 8);
    popover.popup();
}

/// Presents a tooltip/menu strictly below its anchor (fixed alignment without complex math).
pub fn popup_fit_below(popover: &Popover) {
    popover.set_position(PositionType::Bottom);
    if let Some(anchor) = popover.parent() {
        let (origin_x, _) = widget_origin(&anchor);
        let root_width = anchor.root().map(|r| r.width()).unwrap_or(1920);
        if origin_x + anchor.width() / 2 > root_width / 2 {
            popover.set_halign(gtk4::Align::End);
        } else {
            popover.set_halign(gtk4::Align::Start);
        }
    } else {
        popover.set_halign(gtk4::Align::Start);
    }
    popover.set_offset(0, 8);
    popover.popup();
}
