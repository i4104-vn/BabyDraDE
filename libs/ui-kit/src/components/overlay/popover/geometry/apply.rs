use gtk4::prelude::*;
use gtk4::{Align, Popover, PositionType, Widget};

use super::widget::{popover_size, widget_origin};
use super::{
    fit_rect_with_policy, monitor_rect_for, native_rect_for, offset_for_rect, widget_rect,
    CrossAlign, FitPolicy, PopoverFit, ScreenRect,
};

fn apply_offset(popover: &Popover, position: PositionType, native: ScreenRect, target: ScreenRect) {
    popover.set_position(position);
    let (dx, dy) = offset_for_rect(native, target);
    popover.set_offset(dx, dy);
}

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

pub fn fit_popover(
    popover: &Popover,
    preferred: PositionType,
    cross: CrossAlign,
    margin: i32,
    gap: i32,
) -> Option<PopoverFit> {
    fit_popover_with_policy(popover, preferred, cross, margin, gap, FitPolicy::Flip)
}

pub fn fit_popover_default(popover: &Popover, preferred: PositionType) -> Option<PopoverFit> {
    popover.set_position(preferred);
    popover.set_offset(0, 8);
    None
}

pub fn fit_popover_below(popover: &Popover) -> Option<PopoverFit> {
    popover.set_position(PositionType::Bottom);
    popover.set_halign(gtk4::Align::Start);
    popover.set_offset(0, 8);
    None
}

pub fn popup_fit(popover: &Popover, preferred: PositionType) {
    popover.set_position(preferred);
    popover.set_offset(0, 8);
    popover.popup();
}

pub fn popup_fit_below_aligned(popover: &Popover, halign: Align) {
    popover.set_position(PositionType::Bottom);
    popover.set_halign(halign);
    popover.set_offset(0, 8);
    popover.popup();
}

pub fn popup_fit_below(popover: &Popover) {
    let halign = if let Some(anchor) = popover.parent() {
        let (origin_x, _) = widget_origin(&anchor);
        let root_width = anchor.root().map(|r| r.width()).unwrap_or(1920);
        if origin_x + anchor.width() / 2 > root_width / 2 {
            Align::End
        } else {
            Align::Start
        }
    } else {
        Align::Start
    };
    popup_fit_below_aligned(popover, halign);
}
