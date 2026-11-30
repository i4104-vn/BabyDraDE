use std::time::Instant;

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
use ui_kit::components::edge_gesture::{
    draw_edge_gesture, EdgeGestureShape, EdgeGestureSide, EdgeGestureStyle,
};

use crate::modules::input::TouchEdge;
use crate::modules::render::buffer::render_pixels;
use crate::modules::render::CustomRenderElements;
use crate::modules::window::interaction::TouchGestureBuffer;

const SMOOTHING_TAU: f64 = 0.045;
const MIN_VISIBLE_DEPTH: f64 = 0.75;
const MAX_FRAME_DELTA: f64 = 0.05;

#[derive(Default)]
pub(crate) struct EdgeGestureOverlay {
    buffer: Option<MemoryRenderBuffer>,
    region: Option<(i32, i32, i32, i32)>,
    last_key: Option<(i32, i32, i32, i32, u64)>,
    style: EdgeGestureStyle,
    shape: Option<EdgeGestureShape>,
    last_frame: Option<Instant>,
}

impl EdgeGestureOverlay {
    pub(crate) fn new() -> Self {
        Self {
            buffer: None,
            region: None,
            last_key: None,
            style: EdgeGestureStyle::default(),
            shape: None,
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

        let now = Instant::now();
        let dt = self
            .last_frame
            .map_or(1.0 / 60.0, |previous| {
                now.duration_since(previous).as_secs_f64()
            })
            .clamp(0.0, MAX_FRAME_DELTA);
        self.last_frame = Some(now);

        let alpha = 1.0 - (-dt / SMOOTHING_TAU).exp();
        let require_direction = self.shape.is_none();
        let target = extract_edge_shape(touch, threshold, logical_w, logical_h, require_direction);
        self.shape = advance_shape(self.shape, target, alpha);

        let Some(shape) = self.shape else {
            self.buffer = None;
            self.region = None;
            self.last_key = None;
            return Vec::new();
        };

        let region = shape.overlay_region((scale.x, scale.y), screen_w, screen_h);
        if region.2 <= 0 || region.3 <= 0 {
            return Vec::new();
        }

        let render_key = (
            region.0,
            region.1,
            region.2,
            region.3,
            shape.depth.to_bits(),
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

fn lerp(from: f64, to: f64, alpha: f64) -> f64 {
    from + (to - from) * alpha
}

fn advance_shape(
    current: Option<EdgeGestureShape>,
    target: Option<EdgeGestureShape>,
    alpha: f64,
) -> Option<EdgeGestureShape> {
    match (current, target) {
        (None, Some(target)) => Some(EdgeGestureShape {
            depth: 0.0,
            progress: 0.0,
            ..target
        }),
        (Some(current), Some(target)) => Some(EdgeGestureShape {
            side: target.side,
            edge_pos: target.edge_pos,
            center: lerp(current.center, target.center, alpha),
            length: target.length,
            depth: lerp(current.depth, target.depth, alpha),
            progress: lerp(current.progress, target.progress, alpha),
        }),
        (Some(current), None) => {
            let depth = lerp(current.depth, 0.0, alpha);
            (depth >= MIN_VISIBLE_DEPTH).then_some(EdgeGestureShape { depth, ..current })
        }
        (None, None) => None,
    }
}

fn extract_edge_shape(
    touch: &TouchGestureBuffer,
    threshold: f64,
    screen_w: f64,
    screen_h: f64,
    require_direction: bool,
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
            if dx <= 2.0 || (require_direction && dy.abs() * 1.5 > dx.abs()) {
                return None;
            }
            (
                EdgeGestureSide::Left,
                0.0,
                slot_data.current.y.clamp(0.0, screen_h),
                dx,
            )
        }
        TouchEdge::Top => {
            let dx = slot_data.current.x - slot_data.start.x;
            let dy = slot_data.current.y - slot_data.start.y;
            if dy <= 2.0 || (require_direction && dx.abs() * 1.5 > dy.abs()) {
                return None;
            }
            (
                EdgeGestureSide::Top,
                0.0,
                slot_data.current.x.clamp(0.0, screen_w),
                dy,
            )
        }
        TouchEdge::Bottom => {
            let dx = slot_data.current.x - slot_data.start.x;
            let dy = slot_data.start.y - slot_data.current.y;
            if dy <= 2.0 || (require_direction && dx.abs() * 1.5 > dy.abs()) {
                return None;
            }
            (
                EdgeGestureSide::Bottom,
                screen_h,
                slot_data.current.x.clamp(0.0, screen_w),
                dy,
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
    use smithay::backend::input::TouchSlot;
    use smithay::utils::Point;

    #[test]
    fn extract_edge_shape_filters_non_edge_touches() {
        let mut buffer = TouchGestureBuffer::default();
        let slot = TouchSlot::from(Some(1));
        buffer.slots.insert(
            slot,
            crate::modules::window::interaction::TouchSlotData {
                start: Point::from((100.0, 100.0)),
                current: Point::from((150.0, 100.0)),
                start_time_ms: 0,
                edge: None,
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
            crate::modules::window::interaction::TouchSlotData {
                start: Point::from((5.0, 300.0)),
                current: Point::from((55.0, 305.0)),
                start_time_ms: 0,
                edge: Some(TouchEdge::Left),
            },
        );
        let shape = extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, true).expect("shape");
        assert_eq!(shape.side, EdgeGestureSide::Left);
        assert_eq!(shape.center, 305.0);
        assert!(shape.depth > 0.0);
    }

    #[test]
    fn extract_edge_shape_relaxes_direction_once_active() {
        let mut buffer = TouchGestureBuffer::default();
        let slot = TouchSlot::from(Some(1));
        buffer.slots.insert(
            slot,
            crate::modules::window::interaction::TouchSlotData {
                start: Point::from((5.0, 300.0)),
                current: Point::from((45.0, 380.0)),
                start_time_ms: 0,
                edge: Some(TouchEdge::Left),
            },
        );
        assert!(extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, true).is_none());
        assert!(extract_edge_shape(&buffer, 120.0, 1920.0, 1080.0, false).is_some());
    }

    #[test]
    fn advance_shape_slides_out_and_back_in() {
        let target = EdgeGestureShape::new(EdgeGestureSide::Left, 0.0, 300.0, 40.0, 120.0);

        let start = advance_shape(None, Some(target), 0.2).expect("shape");
        assert_eq!(start.depth, 0.0, "first frame starts at the edge");

        let grown = advance_shape(Some(start), Some(target), 0.2).expect("shape");
        assert!(grown.depth > 0.0 && grown.depth < target.depth);

        let settled = advance_shape(Some(grown), Some(target), 1.0).expect("shape");
        assert_eq!(settled.depth, target.depth);

        let shrinking = advance_shape(Some(settled), None, 0.2).expect("shape");
        assert!(shrinking.depth < settled.depth && shrinking.depth > 0.0);

        assert!(advance_shape(Some(shrinking), None, 1.0).is_none());
    }
}
