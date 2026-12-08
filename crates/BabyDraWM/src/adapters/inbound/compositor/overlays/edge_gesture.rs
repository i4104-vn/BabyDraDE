use crate::adapters::inbound::compositor::modules::input::TouchEdge;
use crate::adapters::inbound::compositor::modules::render::buffer::render_pixels;
use crate::adapters::inbound::compositor::modules::render::CustomRenderElements;
use crate::adapters::inbound::compositor::modules::window::models::interaction::TouchGestureBuffer;
use smithay::{
    backend::allocator::Fourcc,
    backend::renderer::{
        element::{
            memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
            Kind,
        },
        glow::GlowRenderer,
    },
    utils::{Buffer, Physical, Point, Rectangle, Scale, Transform},
};
use std::time::Instant;
use ui_kit::components::edge_gesture::{
    draw_edge_gesture, EdgeGestureShape, EdgeGestureSide, EdgeGestureStyle,
};

const OVERLAY_START_PULL: f64 = 14.0;
const MIN_ACTIVE_DEPTH: f64 = 3.0;
const OVERLAY_MAX_DEPTH: f64 = 40.0;
const OVERLAY_PAD: f64 = 6.0;
const CENTER_SMOOTHING_TAU: f64 = 1.0;
const MAX_FRAME_DELTA: f64 = 5.0;

type RenderKey = (i32, i32, i32, i32, EdgeGestureSide, u64, u64, u64);

#[derive(Default)]
pub(crate) struct EdgeGestureOverlay {
    buffer: Option<MemoryRenderBuffer>,
    region: Option<(i32, i32, i32, i32)>,
    last_key: Option<RenderKey>,
    style: EdgeGestureStyle,
    active: bool,
    smoothed_center: Option<f64>,
    last_frame: Option<Instant>,
}

impl EdgeGestureOverlay {
    pub(crate) fn new() -> Self {
        Self {
            buffer: None,
            region: None,
            last_key: None,
            style: EdgeGestureStyle::default(),
            active: false,
            smoothed_center: None,
            last_frame: None,
        }
    }

    pub(crate) fn render(
        &mut self,
        renderer: &mut GlowRenderer,
        touch: &TouchGestureBuffer,
        threshold: f64,
        size: (i32, i32),
        scale: Scale<f64>,
    ) -> Vec<CustomRenderElements> {
        let (screen_w, screen_h) = (size.0.max(1), size.1.max(1));
        let logical_w = screen_w as f64 / scale.x;
        let logical_h = screen_h as f64 / scale.y;

        let target = extract_edge_shape(touch, threshold, logical_w, logical_h, self.active);
        self.active = target.is_some();

        let Some(mut shape) = target else {
            self.buffer = None;
            self.region = None;
            self.last_key = None;
            self.smoothed_center = None;
            self.last_frame = None;
            return Vec::new();
        };

        shape.depth = shape.depth.min(OVERLAY_MAX_DEPTH);
        shape.length = match shape.side {
            EdgeGestureSide::Left | EdgeGestureSide::Right => logical_h,
            EdgeGestureSide::Top | EdgeGestureSide::Bottom => logical_w,
        };

        let now = Instant::now();
        let dt = self
            .last_frame
            .map_or(1.0 / 60.0, |previous| {
                now.duration_since(previous).as_secs_f64()
            })
            .clamp(0.0, MAX_FRAME_DELTA);
        self.last_frame = Some(now);

        // Only the apex follows the finger; the two tails stay pinned to the
        // screen corners through `shape.length`.
        let alpha = 1.0 - (-dt / CENTER_SMOOTHING_TAU).exp();
        shape.center = smooth_center(self.smoothed_center, shape.center, alpha, shape.length);
        self.smoothed_center = Some(shape.center);

        let region = overlay_region(&shape, (scale.x, scale.y), screen_w, screen_h);
        if region.2 <= 0 || region.3 <= 0 {
            return Vec::new();
        }

        let render_key = (
            region.0,
            region.1,
            region.2,
            region.3,
            shape.side,
            shape.center.to_bits(),
            shape.depth.to_bits(),
            shape.length.to_bits(),
        );

        if self.region != Some(region) {
            self.buffer = Some(MemoryRenderBuffer::new(
                Fourcc::Argb8888,
                (region.2, region.3),
                1,
                Transform::Normal,
                None,
            ));
            self.region = Some(region);
            self.last_key = None;
        }

        if self.last_key != Some(render_key) {
            let (origin_x, origin_y, buffer_w, buffer_h) = region;
            let style = self.style;
            let shape_copy = shape;

            if let Some(buf) = self.buffer.as_mut() {
                if let Some(pixels) =
                    render_pixels(buffer_w, buffer_h, scale, (origin_x, origin_y), |ctx| {
                        draw_edge_gesture(ctx, &shape_copy, &style)
                    })
                {
                    let mut context = buf.render();
                    let _ = context.draw(|target| {
                        if target.len() == pixels.len() {
                            target.copy_from_slice(&pixels);
                            Ok::<_, ()>(vec![Rectangle::<i32, Buffer>::from_size(
                                (buffer_w, buffer_h).into(),
                            )])
                        } else {
                            Ok::<_, ()>(Vec::new())
                        }
                    });
                    self.last_key = Some(render_key);
                }
            }
        }

        let mut elements = Vec::new();
        if let (Some(buf), Some((origin_x, origin_y, _, _))) = (self.buffer.as_mut(), self.region) {
            if let Ok(elem) = MemoryRenderBufferRenderElement::from_buffer(
                renderer,
                Point::<f64, Physical>::from((f64::from(origin_x), f64::from(origin_y))),
                buf,
                None,
                None,
                None,
                Kind::Unspecified,
            ) {
                elements.push(CustomRenderElements::Memory(elem));
            }
        }

        elements
    }
}

fn smooth_center(previous: Option<f64>, target: f64, alpha: f64, length: f64) -> f64 {
    match previous {
        Some(previous) => previous + (target - previous) * alpha,
        None => target,
    }
    .clamp(0.0, length)
}

fn overlay_region(
    shape: &EdgeGestureShape,
    scale: (f64, f64),
    screen_w: i32,
    screen_h: i32,
) -> (i32, i32, i32, i32) {
    let thickness = shape.depth + OVERLAY_PAD;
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

fn extract_edge_shape(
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
            if !active && (dx <= OVERLAY_START_PULL || dy.abs() * 1.5 > dx.abs()) {
                return None;
            }
            (
                EdgeGestureSide::Left,
                0.0,
                slot_data.current.y.clamp(0.0, screen_h),
                dx.max(MIN_ACTIVE_DEPTH),
            )
        }
        TouchEdge::Right => {
            let dx = slot_data.start.x - slot_data.current.x;
            let dy = slot_data.current.y - slot_data.start.y;
            if !active && (dx <= OVERLAY_START_PULL || dy.abs() * 1.5 > dx.abs()) {
                return None;
            }
            (
                EdgeGestureSide::Right,
                screen_w,
                slot_data.current.y.clamp(0.0, screen_h),
                dx.max(MIN_ACTIVE_DEPTH),
            )
        }
        TouchEdge::Bottom => {
            let dx = slot_data.current.x - slot_data.start.x;
            let dy = slot_data.start.y - slot_data.current.y;
            if !active && (dy <= OVERLAY_START_PULL || dx.abs() * 1.5 > dy.abs()) {
                return None;
            }
            (
                EdgeGestureSide::Bottom,
                screen_h,
                slot_data.current.x.clamp(0.0, screen_w),
                dy.max(MIN_ACTIVE_DEPTH),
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
    use crate::adapters::inbound::compositor::modules::window::models::interaction::TouchSlotData;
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
        assert!(shape.depth > 0.0 && shape.depth < MIN_ACTIVE_DEPTH);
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
