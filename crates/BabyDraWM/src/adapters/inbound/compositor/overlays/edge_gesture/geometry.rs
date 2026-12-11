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
mod tests {
    use super::*;
    use crate::adapters::inbound::compositor::modules::input::TouchSlotData;
    use common::constants::input::EDGE_GESTURE_MIN_ACTIVE_DEPTH;
    use smithay::backend::input::TouchSlot;
    use smithay::utils::Point;

    #[test]
    fn extract_edge_shape_filters_non_edge_touches() {
        let mut buffer = TouchGestureBuffer::default();
        let slot = TouchSlot::from(Some(1));
        buffer.slots.insert(
            slot,
            TouchSlotData {
                start: Point::from((100.0, 100.0)),
                current: Point::from((150.0, 100.0)),
                start_time_ms: 0,
                edge: None,
                max_pull: 0.0,
            },
        );
        assert!(extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, true).is_none());
    }

    #[test]
    fn extract_edge_shape_tracks_left_edge_pull() {
        let mut buffer = TouchGestureBuffer::default();
        let slot = TouchSlot::from(Some(1));
        buffer.slots.insert(
            slot,
            TouchSlotData {
                start: Point::from((5.0, 300.0)),
                current: Point::from((55.0, 305.0)),
                start_time_ms: 0,
                edge: Some(TouchEdge::Left),
                max_pull: 0.0,
            },
        );
        let shape = extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, false).expect("shape");
        assert_eq!(shape.side, EdgeGestureSide::Left);
        assert_eq!(shape.center, 305.0);
        assert!(shape.depth > 0.0);
    }

    #[test]
    fn extract_edge_shape_tracks_right_edge_pull() {
        let mut buffer = TouchGestureBuffer::default();
        let slot = TouchSlot::from(Some(1));
        buffer.slots.insert(
            slot,
            TouchSlotData {
                start: Point::from((1915.0, 300.0)),
                current: Point::from((1865.0, 305.0)),
                start_time_ms: 0,
                edge: Some(TouchEdge::Right),
                max_pull: 0.0,
            },
        );
        let shape = extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, false).expect("shape");
        assert_eq!(shape.side, EdgeGestureSide::Right);
        assert_eq!(shape.center, 305.0);
        assert!(shape.depth > 0.0);
    }

    #[test]
    fn extract_edge_shape_stays_visible_with_loose_direction_once_active() {
        let mut buffer = TouchGestureBuffer::default();
        let slot = TouchSlot::from(Some(1));
        buffer.slots.insert(
            slot,
            TouchSlotData {
                start: Point::from((5.0, 300.0)),
                current: Point::from((45.0, 380.0)),
                start_time_ms: 0,
                edge: Some(TouchEdge::Left),
                max_pull: 0.0,
            },
        );
        assert!(extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, false).is_none());
        assert!(extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, true).is_some());
    }

    #[test]
    fn extract_edge_shape_ignores_small_pulls() {
        let mut buffer = TouchGestureBuffer::default();
        let slot = TouchSlot::from(Some(1));
        buffer.slots.insert(
            slot,
            TouchSlotData {
                start: Point::from((5.0, 300.0)),
                current: Point::from((15.0, 300.0)),
                start_time_ms: 0,
                edge: Some(TouchEdge::Left),
                max_pull: 0.0,
            },
        );
        assert!(extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, false).is_none());
        assert!(
            extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, true).is_some(),
            "an active overlay stays visible until the finger is released"
        );
    }

    #[test]
    fn extract_edge_shape_stays_visible_when_pulled_back_to_the_edge() {
        let mut buffer = TouchGestureBuffer::default();
        let slot = TouchSlot::from(Some(1));
        buffer.slots.insert(
            slot,
            TouchSlotData {
                start: Point::from((5.0, 300.0)),
                current: Point::from((1.0, 300.0)),
                start_time_ms: 0,
                edge: Some(TouchEdge::Left),
                max_pull: 0.0,
            },
        );
        let shape = extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, true).expect("shape");
        assert!(shape.depth > 0.0 && shape.depth < EDGE_GESTURE_MIN_ACTIVE_DEPTH);
    }

    #[test]
    fn smooth_center_follows_the_finger_between_the_corners() {
        assert_eq!(smooth_center(None, 900.0, 0.5, 1000.0), 900.0);

        let eased = smooth_center(Some(200.0), 900.0, 0.5, 1000.0);
        assert!(eased > 200.0 && eased < 900.0);

        assert_eq!(smooth_center(Some(500.0), -100.0, 1.0, 1000.0), 0.0);
        assert_eq!(smooth_center(Some(500.0), 1200.0, 1.0, 1000.0), 1000.0);
    }

    #[test]
    fn overlay_region_spans_the_whole_edge() {
        let shape = EdgeGestureShape {
            side: EdgeGestureSide::Left,
            edge_pos: 0.0,
            center: 300.0,
            length: 2560.0,
            depth: 26.0,
            progress: 0.5,
        };
        assert_eq!(
            overlay_region(&shape, (1.0, 1.0), 1600, 2560),
            (0, 0, 32, 2560)
        );

        let bottom = EdgeGestureShape {
            side: EdgeGestureSide::Bottom,
            edge_pos: 2560.0,
            center: 800.0,
            length: 1600.0,
            depth: 26.0,
            progress: 0.5,
        };
        assert_eq!(
            overlay_region(&bottom, (1.0, 1.0), 1600, 2560),
            (0, 2528, 1600, 32)
        );
    }
}
