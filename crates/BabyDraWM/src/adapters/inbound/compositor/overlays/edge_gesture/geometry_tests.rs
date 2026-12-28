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
