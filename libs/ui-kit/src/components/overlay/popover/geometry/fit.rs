use gtk4::PositionType;

use super::{CrossAlign, FitPolicy, ScreenRect};

pub fn flip_position(position: PositionType) -> PositionType {
    match position {
        PositionType::Bottom => PositionType::Top,
        PositionType::Top => PositionType::Bottom,
        PositionType::Left => PositionType::Right,
        PositionType::Right => PositionType::Left,
        _ => PositionType::Bottom,
    }
}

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

fn fits_axis(rect: ScreenRect, bounds: ScreenRect, position: PositionType) -> bool {
    match position {
        PositionType::Left | PositionType::Right => {
            rect.x >= bounds.x && rect.right() <= bounds.right()
        }
        _ => rect.y >= bounds.y && rect.bottom() <= bounds.bottom(),
    }
}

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

pub fn offset_for_rect(native: ScreenRect, target: ScreenRect) -> (i32, i32) {
    (
        target.x.saturating_sub(native.x),
        target.y.saturating_sub(native.y),
    )
}
