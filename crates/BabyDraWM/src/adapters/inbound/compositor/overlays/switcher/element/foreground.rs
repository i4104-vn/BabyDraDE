use crate::adapters::inbound::compositor::modules::render::buffer::render_pixels;
use crate::adapters::inbound::compositor::modules::render::CustomRenderElements;
use crate::adapters::inbound::compositor::overlays::switcher::models::RenderKey;
use crate::adapters::inbound::compositor::overlays::switcher::models::SwitcherOverlay;
use crate::adapters::inbound::compositor::overlays::switcher::{
    render::{draw_switcher_foreground, SwitcherLayout},
    AltTabSwitcher,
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

pub(super) fn update(
    overlay: &mut SwitcherOverlay,
    switcher: &AltTabSwitcher,
    layout: &SwitcherLayout,
    region: (i32, i32, i32, i32),
    scale: Scale<f64>,
    render_key: RenderKey,
) {
    if overlay.fg_region != Some(region) {
        overlay.fg_buffer = Some(MemoryRenderBuffer::new(
            Fourcc::Argb8888,
            (region.2, region.3),
            1,
            Transform::Normal,
            None,
        ));
        overlay.fg_region = Some(region);
        overlay.last_rendered = None;
    }

    if overlay.last_rendered != Some(render_key) {
        let (origin_x, origin_y, buffer_w, buffer_h) = region;
        let uploaded = overlay
            .fg_buffer
            .as_mut()
            .and_then(|fg_buf| {
                let pixels =
                    render_pixels(buffer_w, buffer_h, scale, (origin_x, origin_y), |ctx| {
                        draw_switcher_foreground(ctx, switcher, layout)
                    })?;
                let mut context = fg_buf.render();
                context
                    .draw(|buf| {
                        if buf.len() == pixels.len() {
                            buf.copy_from_slice(&pixels);
                            Ok(vec![Rectangle::<i32, Buffer>::from_size(
                                (buffer_w, buffer_h).into(),
                            )])
                        } else {
                            Err(())
                        }
                    })
                    .ok()
            })
            .is_some();
        if uploaded {
            overlay.last_rendered = Some(render_key);
        }
    }
}

pub(super) fn elements(
    overlay: &mut SwitcherOverlay,
    renderer: &mut GlowRenderer,
    scale: Scale<f64>,
    slide_x: f64,
    presence: f64,
) -> Vec<CustomRenderElements> {
    let mut elements = Vec::new();
    if let (Some(fg_buf), Some((origin_x, origin_y, _, _))) =
        (overlay.fg_buffer.as_mut(), overlay.fg_region)
    {
        if let Ok(elem) = MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            Point::<f64, Physical>::from((
                f64::from(origin_x) + slide_x * scale.x,
                f64::from(origin_y),
            )),
            fg_buf,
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

pub(super) fn overlay_region(
    layout: &SwitcherLayout,
    scale: Scale<f64>,
    screen_w: i32,
    screen_h: i32,
) -> (i32, i32, i32, i32) {
    let left = layout.preview.x.min(layout.panel.x) - 24.0;
    let right = (layout.panel.x + layout.panel.width).max(layout.preview.x + layout.preview.width)
        + 24.0
        + common::constants::launcher::PANEL_WIDTH;
    let top = layout.preview.y.min(layout.panel.y) - 24.0;
    let bottom =
        (layout.preview.y + layout.preview.height).max(layout.panel.y + layout.panel.height) + 24.0;

    let x0 = (left * scale.x).floor().clamp(0.0, f64::from(screen_w)) as i32;
    let y0 = (top * scale.y).floor().clamp(0.0, f64::from(screen_h)) as i32;
    let x1 = (right * scale.x).ceil().clamp(0.0, f64::from(screen_w)) as i32;
    let y1 = (bottom * scale.y).ceil().clamp(0.0, f64::from(screen_h)) as i32;

    (x0, y0, (x1 - x0).max(1), (y1 - y0).max(1))
}
