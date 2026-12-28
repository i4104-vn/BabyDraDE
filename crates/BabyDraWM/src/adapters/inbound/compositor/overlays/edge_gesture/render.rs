use super::geometry::{extract_edge_shape, overlay_region, smooth_center};
use super::EdgeGestureOverlay;
use crate::adapters::inbound::compositor::modules::input::TouchGestureBuffer;
use crate::adapters::inbound::compositor::modules::render::buffer::render_pixels;
use crate::adapters::inbound::compositor::modules::render::CustomRenderElements;
use common::constants::input::{
    EDGE_GESTURE_CENTER_SMOOTHING_TAU, EDGE_GESTURE_MAX_DEPTH, EDGE_GESTURE_MAX_FRAME_DELTA,
};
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
use ui_kit::components::edge_gesture::{draw_edge_gesture, EdgeGestureSide};

impl EdgeGestureOverlay {
    pub(crate) fn render(
        &mut self,
        renderer: &mut GlowRenderer,
        touch: &TouchGestureBuffer,
        threshold: f64,
        size: (i32, i32),
        scale: Scale<f64>,
    ) -> Vec<CustomRenderElements> {
        let (screen_w, screen_h) = (size.0.max(1), size.1.max(1));
        let logical_w = f64::from(screen_w) / scale.x;
        let logical_h = f64::from(screen_h) / scale.y;

        let target = extract_edge_shape(touch, threshold, logical_w, logical_h, self.active);
        self.active = target.is_some();

        let Some(mut shape) = target else {
            self.reset();
            return Vec::new();
        };

        shape.depth = shape.depth.min(EDGE_GESTURE_MAX_DEPTH);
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
            .clamp(0.0, EDGE_GESTURE_MAX_FRAME_DELTA);
        self.last_frame = Some(now);

        let alpha = 1.0 - (-dt / EDGE_GESTURE_CENTER_SMOOTHING_TAU).exp();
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
