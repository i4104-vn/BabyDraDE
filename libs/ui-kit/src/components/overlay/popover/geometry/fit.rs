use gtk4::PositionType;

use super::{CrossAlign, FitPolicy, ScreenRect};

/// Returns the position opposite to `position` (Bottom <-> Top, Left <-> Right).
pub fn flip_position(position: PositionType) -> PositionType {
    match position {
        PositionType::Bottom => PositionType::Top,
        PositionType::Top => PositionType::Bottom,
        PositionType::Left => PositionType::Right,
        PositionType::Right => PositionType::Left,
        _ => PositionType::Bottom,
    }
}

/// Computes the raw popover rectangle for `position` around `anchor`, without
/// any clamping or flipping. `size` is `(width, height)`.
pub fn rect_for_position(
    anchor: ScreenRect,
    position: PositionType,
    size: (i32, i32),
    gap: i32,
    cross: CrossAlign,
) -> ScreenRect {
    let gap = gap.max(0);
    let width = size.0.max(0);
    let height = size.1.max(0);

    let cross_x = match cross {
        CrossAlign::Start => anchor.x,
        CrossAlign::End => anchor.right() - width,
    };
    let cross_y = match cross {
        CrossAlign::Start => anchor.y,
        CrossAlign::End => anchor.bottom() - height,
    };

    match position {
        PositionType::Bottom => ScreenRect::new(cross_x, anchor.bottom() + gap, width, height),
        PositionType::Top => ScreenRect::new(cross_x, anchor.y - gap - height, width, height),
        PositionType::Right => ScreenRect::new(anchor.right() + gap, cross_y, width, height),
        PositionType::Left => ScreenRect::new(anchor.x - gap - width, cross_y, width, height),
        _ => ScreenRect::new(cross_x, anchor.bottom() + gap, width, height),
    }
}

/// Clamps `rect` inside `bounds`, inset by `margin`. Oversized rectangles are
/// shrunk so that both edges stay reachable.
pub fn clamp_to_bounds(rect: ScreenRect, bounds: ScreenRect, margin: i32) -> ScreenRect {
    let area = bounds.inset(margin);
    let width = rect.width.clamp(0, area.width);
    let height = rect.height.clamp(0, area.height);
    let max_x = area.right().saturating_sub(width).max(area.x);
    let max_y = area.bottom().saturating_sub(height).max(area.y);

    ScreenRect::new(
        rect.x.clamp(area.x, max_x),
        rect.y.clamp(area.y, max_y),
        width,
        height,
    )
}

/// Returns whether a rectangle fits inside `bounds` along the axis relevant to
/// `position` (vertical axis for Top/Bottom, horizontal axis for Left/Right).
fn fits_axis(rect: ScreenRect, bounds: ScreenRect, position: PositionType) -> bool {
    match position {
        PositionType::Left | PositionType::Right => {
            rect.x >= bounds.x && rect.right() <= bounds.right()
        }
        _ => rect.y >= bounds.y && rect.bottom() <= bounds.bottom(),
    }
}

/// Clamps a fitted rectangle to `area` while keeping it on the requested side
/// of `anchor`. Unlike [`clamp_to_bounds`], this never shifts the popover back
/// across the anchor: the cross axis is clamped normally, the main axis is
/// clamped to `[anchor side + gap, area edge]` and the size is shrunk to fit.
/// With no room at all the popover collapses to zero size instead of covering
/// the anchor.
fn clamp_on_side(
    rect: ScreenRect,
    anchor: ScreenRect,
    position: PositionType,
    area: ScreenRect,
    gap: i32,
    cross: CrossAlign,
) -> ScreenRect {
    let gap = gap.max(0);
    match position {
        PositionType::Bottom | PositionType::Top => {
            let width = rect.width.clamp(0, area.width);
            let max_x = area.right().saturating_sub(width).max(area.x);
            let x = match cross {
                CrossAlign::Start => rect.x.clamp(area.x, max_x),
                CrossAlign::End => anchor.right().saturating_sub(width).clamp(area.x, max_x),
            };
            if position == PositionType::Bottom {
                let min_y = anchor.bottom().saturating_add(gap);
                let y = rect.y.max(min_y).min(area.bottom());
                let height = area.bottom().saturating_sub(y).min(rect.height.max(0));
                ScreenRect::new(x, y, width, height)
            } else {
                let max_bottom = anchor.y.saturating_sub(gap);
                let bottom = rect.bottom().min(max_bottom).max(area.y);
                let height = bottom.saturating_sub(area.y).min(rect.height.max(0));
                ScreenRect::new(x, bottom - height, width, height)
            }
        }
        PositionType::Left | PositionType::Right => {
            let height = rect.height.clamp(0, area.height);
            let max_y = area.bottom().saturating_sub(height).max(area.y);
            let y = match cross {
                CrossAlign::Start => rect.y.clamp(area.y, max_y),
                CrossAlign::End => anchor.bottom().saturating_sub(height).clamp(area.y, max_y),
            };
            if position == PositionType::Right {
                let min_x = anchor.right().saturating_add(gap);
                let x = rect.x.max(min_x).min(area.right());
                let width = area.right().saturating_sub(x).min(rect.width.max(0));
                ScreenRect::new(x, y, width, height)
            } else {
                let max_right = anchor.x.saturating_sub(gap);
                let right = rect.right().min(max_right).max(area.x);
                let width = right.saturating_sub(area.x).min(rect.width.max(0));
                ScreenRect::new(right - width, y, width, height)
            }
        }
        _ => clamp_to_bounds(rect, area, 0),
    }
}

/// Computes the final popover position and rectangle.
///
/// If the popover does not fit on the preferred side of `anchor`, the opposite
/// side is tried (unless `policy` is [`FitPolicy::KeepSide`]). Afterwards the
/// rectangle is clamped inside `area` without ever crossing back over the
/// anchor.
pub fn fit_rect_with_policy(
    anchor: ScreenRect,
    preferred: PositionType,
    size: (i32, i32),
    bounds: ScreenRect,
    margin: i32,
    gap: i32,
    cross: CrossAlign,
    policy: FitPolicy,
) -> (PositionType, ScreenRect) {
    let area = bounds.inset(margin);
    let mut position = preferred;
    let mut rect = rect_for_position(anchor, position, size, gap, cross);

    if !fits_axis(rect, area, position) && policy == FitPolicy::Flip {
        let flipped = flip_position(position);
        let flipped_rect = rect_for_position(anchor, flipped, size, gap, cross);
        if fits_axis(flipped_rect, area, flipped) {
            position = flipped;
            rect = flipped_rect;
        }
    }

    (
        position,
        clamp_on_side(rect, anchor, position, area, gap, cross),
    )
}

/// Computes the final popover position and rectangle, allowing a flip to the
/// opposite side when the preferred side lacks room.
pub fn fit_rect(
    anchor: ScreenRect,
    preferred: PositionType,
    size: (i32, i32),
    bounds: ScreenRect,
    margin: i32,
    gap: i32,
    cross: CrossAlign,
) -> (PositionType, ScreenRect) {
    fit_rect_with_policy(
        anchor,
        preferred,
        size,
        bounds,
        margin,
        gap,
        cross,
        FitPolicy::Flip,
    )
}

/// Returns the GTK pointing rectangle (parent-widget coordinates) that places
/// a 1x1-pointed popover exactly at `rect` (screen/toplevel coordinates).
///
/// GTK anchors a Bottom popover's *top* edge to the pointing rect's bottom
/// edge, a Top popover's *bottom* edge to the pointing rect's top edge, and
/// likewise horizontally; `halign`/`valign` select the cross-axis edge. The
/// main-axis correction is only the 1px size of the pointing rect, never the
/// anchor's size.
///
/// `origin` is the parent widget's origin in screen/toplevel coordinates.
/// Retained for callers that position a popover with an explicit pointing
/// rectangle; the fitters in this module do not use it (see the module docs).
pub fn pointing_rect_for(
    rect: ScreenRect,
    position: PositionType,
    cross: CrossAlign,
    origin: (i32, i32),
) -> ScreenRect {
    let (x, y) = match (position, cross) {
        (PositionType::Bottom, CrossAlign::Start) => (rect.x, rect.y - 1),
        (PositionType::Bottom, CrossAlign::End) => (rect.right() - 1, rect.y - 1),
        (PositionType::Top, CrossAlign::Start) => (rect.x, rect.bottom()),
        (PositionType::Top, CrossAlign::End) => (rect.right() - 1, rect.bottom()),
        (PositionType::Right, CrossAlign::Start) => (rect.x - 1, rect.y),
        (PositionType::Right, CrossAlign::End) => (rect.x - 1, rect.bottom() - 1),
        (PositionType::Left, CrossAlign::Start) => (rect.right(), rect.y),
        (PositionType::Left, CrossAlign::End) => (rect.right(), rect.bottom() - 1),
        _ => (rect.x, rect.y - 1),
    };
    ScreenRect::new(x.saturating_sub(origin.0), y.saturating_sub(origin.1), 1, 1)
}

/// Mirrors GTK's placement of a popover around an explicit pointing rectangle.
/// Kept as the pure counterpart of [`pointing_rect_for`] for callers that
/// manage the pointing rectangle themselves.
pub fn popover_rect_from_pointing(
    pointing: ScreenRect,
    position: PositionType,
    cross: CrossAlign,
    size: (i32, i32),
) -> ScreenRect {
    let width = size.0.max(0);
    let height = size.1.max(0);
    let cross_x = match cross {
        CrossAlign::Start => pointing.x,
        CrossAlign::End => pointing.right() - width,
    };
    let cross_y = match cross {
        CrossAlign::Start => pointing.y,
        CrossAlign::End => pointing.bottom() - height,
    };
    match position {
        PositionType::Bottom => ScreenRect::new(cross_x, pointing.bottom(), width, height),
        PositionType::Top => ScreenRect::new(cross_x, pointing.y - height, width, height),
        PositionType::Right => ScreenRect::new(pointing.right(), cross_y, width, height),
        PositionType::Left => ScreenRect::new(pointing.x - width, cross_y, width, height),
        _ => ScreenRect::new(cross_x, pointing.bottom(), width, height),
    }
}

/// Rectangle GTK places a popover in when no pointing rectangle and no offset
/// are set.
///
/// With GTK's default alignment (`Fill`/`Center` behaves as `Center` here) a
/// popup is centered on the anchor's cross axis and its leading main-axis edge
/// touches the anchor's trailing edge. `size` is `(width, height)` and the
/// result is in the same (toplevel/screen) coordinate space as `anchor`.
///
/// This models GTK's *native* placement; this module only computes the offset
/// that shifts it onto the fitted rectangle. It never writes a pointing rect
/// for widget-anchored popovers.
pub fn native_rect_for(anchor: ScreenRect, position: PositionType, size: (i32, i32)) -> ScreenRect {
    let width = size.0.max(0);
    let height = size.1.max(0);
    let cross_x = anchor.x + anchor.width / 2 - width / 2;
    let cross_y = anchor.y + anchor.height / 2 - height / 2;

    match position {
        PositionType::Bottom => ScreenRect::new(cross_x, anchor.bottom(), width, height),
        PositionType::Top => ScreenRect::new(cross_x, anchor.y - height, width, height),
        PositionType::Right => ScreenRect::new(anchor.right(), cross_y, width, height),
        PositionType::Left => ScreenRect::new(anchor.x - width, cross_y, width, height),
        _ => ScreenRect::new(cross_x, anchor.bottom(), width, height),
    }
}

/// Offset that moves a natively placed popover from `native` onto `target`.
///
/// The values are passed straight to `Popover::set_offset()`; GTK applies them
/// on top of its own placement, leaving the caller's pointing rect untouched.
pub fn offset_for_rect(native: ScreenRect, target: ScreenRect) -> (i32, i32) {
    (
        target.x.saturating_sub(native.x),
        target.y.saturating_sub(native.y),
    )
}
