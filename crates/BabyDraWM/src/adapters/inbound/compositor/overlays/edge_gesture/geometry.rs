use crate::adapters::inbound::compositor::modules::input::TouchEdge;
use crate::adapters::inbound::compositor::modules::input::TouchGestureBuffer;
use common::constants::input::{
    EDGE_GESTURE_MIN_ACTIVE_DEPTH, EDGE_GESTURE_PAD, EDGE_GESTURE_START_PULL,
};
use ui_kit::components::edge_gesture::{EdgeGestureShape, EdgeGestureSide};

pub(super) fn smooth_center(previous: Option<f64>, target: f64, alpha: f64, length: f64) -> f64 {
    match previous {
        Some(previous) => previous + (target - previous) * alpha,
        None => target,
    }
    .clamp(0.0, length)
}

pub(super) fn overlay_region(
    shape: &EdgeGestureShape,
    scale: (f64, f64),
    screen_w: i32,
    screen_h: i32,
) -> (i32, i32, i32, i32) {
    let thickness = shape.depth + EDGE_GESTURE_PAD;
    match shape.side {
        EdgeGestureSide::Left => {
            let width = (thickness * scale.0).ceil().max(1.0) as i32;
            (0, 0, width.min(screen_w), screen_h)
        }
        EdgeGestureSide::Right => {
            let width = (thickness * scale.0).ceil().max(1.0) as i32;
            ((screen_w - width).max(0), 0, width.min(screen_w), screen_h)
        }
        EdgeGestureSide::Top => {
            let height = (thickness * scale.1).ceil().max(1.0) as i32;
            (0, 0, screen_w, height.min(screen_h))
        }
        EdgeGestureSide::Bottom => {
            let height = (thickness * scale.1).ceil().max(1.0) as i32;
            (
                0,
                (screen_h - height).max(0),
                screen_w,
                height.min(screen_h),
            )
        }
    }
}

pub(super) fn extract_edge_shape(
    touch: &TouchGestureBuffer,
    threshold: f64,
    screen_w: f64,
    screen_h: f64,
    active: bool,
) -> Option<EdgeGestureShape> {
    if touch.consumed || touch.slots.len() != 1 {
        return None;
    }

    let slot_data = touch.slots.values().next()?;
    let edge = slot_data.edge?;

    let (side, edge_pos, center, pull_distance) = match edge {
        TouchEdge::Left => {
            let dx = slot_data.current.x - slot_data.start.x;
            let dy = slot_data.current.y - slot_data.start.y;
            if !active && (dx <= EDGE_GESTURE_START_PULL || dy.abs() * 1.5 > dx.abs()) {
                return None;
            }
            (
                EdgeGestureSide::Left,
                0.0,
                slot_data.current.y.clamp(0.0, screen_h),
                dx.max(EDGE_GESTURE_MIN_ACTIVE_DEPTH),
            )
        }
        TouchEdge::Right => {
            let dx = slot_data.start.x - slot_data.current.x;
            let dy = slot_data.current.y - slot_data.start.y;
            if !active && (dx <= EDGE_GESTURE_START_PULL || dy.abs() * 1.5 > dx.abs()) {
                return None;
            }
            (
                EdgeGestureSide::Right,
                screen_w,
                slot_data.current.y.clamp(0.0, screen_h),
                dx.max(EDGE_GESTURE_MIN_ACTIVE_DEPTH),
            )
        }
        TouchEdge::Bottom => {
            let dx = slot_data.current.x - slot_data.start.x;
            let dy = slot_data.start.y - slot_data.current.y;
            if !active && (dy <= EDGE_GESTURE_START_PULL || dx.abs() * 1.5 > dy.abs()) {
                return None;
            }
            (
                EdgeGestureSide::Bottom,
                screen_h,
                slot_data.current.x.clamp(0.0, screen_w),
                dy.max(EDGE_GESTURE_MIN_ACTIVE_DEPTH),
            )
        }
    };

    Some(EdgeGestureShape::new(
        side,
        edge_pos,
        center,
        pull_distance,
        threshold,
    ))
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;
