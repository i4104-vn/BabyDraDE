use crate::adapters::inbound::compositor::modules::render::CustomRenderElements;
use crate::adapters::inbound::compositor::overlays::launcher::backdrop::{
    render_backdrop, BackdropContext,
};
use crate::adapters::inbound::compositor::overlays::switcher::models::SwitcherOverlay;
use common::constants::launcher::{BACKDROP_WIDTH_MIN, BACKDROP_WIDTH_RATIO};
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

pub(super) fn update(
    overlay: &mut SwitcherOverlay,
    logical_w: f64,
    width: i32,
    height: i32,
    scale: Scale<f64>,
) -> i32 {
    let gradient_w = (logical_w * BACKDROP_WIDTH_RATIO)
        .max(BACKDROP_WIDTH_MIN)
        .min(logical_w);
    let backdrop_w = ((gradient_w * scale.x).ceil() as i32).clamp(1, width);
    let backdrop_size = (backdrop_w, height);
    if overlay.backdrop_buffer.is_none() || overlay.backdrop_size != Some(backdrop_size) {
        if let Some(pixels) = render_backdrop(&BackdropContext {
            width: backdrop_w,
            height,
            scale,
            gradient_w,
            presence: 1.0,
            gradient_from_right: true,
        }) {
            let mut buffer = MemoryRenderBuffer::new(
                Fourcc::Argb8888,
                backdrop_size,
                1,
                Transform::Normal,
                None,
            );
            let uploaded = {
                let mut context = buffer.render();
                context.draw(|dst| {
                    if dst.len() != pixels.len() {
                        return Err(());
                    }
                    dst.copy_from_slice(&pixels);
                    Ok(vec![Rectangle::<i32, Buffer>::from_size(
                        backdrop_size.into(),
                    )])
                })
            };
            if uploaded.is_ok() {
                overlay.backdrop_buffer = Some(buffer);
                overlay.backdrop_size = Some(backdrop_size);
            }
        }
    }

    backdrop_w
}

pub(super) fn elements(
    overlay: &SwitcherOverlay,
    backdrop_w: i32,
    width: i32,
    renderer: &mut GlowRenderer,
    presence: f64,
) -> Vec<CustomRenderElements> {
    let mut elements = Vec::new();
    if let Some(backdrop) = overlay.backdrop_buffer.as_ref() {
        let backdrop_x = f64::from((width - backdrop_w).max(0));
        if let Ok(elem) = MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            Point::<f64, Physical>::from((backdrop_x, 0.0)),
            backdrop,
            Some(presence as f32),
            None,
            None,
            Kind::Unspecified,
        ) {
            elements.push(CustomRenderElements::Memory(elem));
        }
    }
    elements
}
