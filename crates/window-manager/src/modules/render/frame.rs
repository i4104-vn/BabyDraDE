use smithay::{backend::renderer::glow::GlowRenderer, wayland::shell::wlr_layer::Layer};

use super::elements::{render_layer_surfaces, render_window, CustomRenderElements};

pub(crate) use crate::modules::render::models::FrameContext;

pub(crate) fn compose_frame(
    renderer: &mut GlowRenderer,
    ctx: FrameContext<'_>,
) -> Vec<CustomRenderElements> {
    let FrameContext {
        output,
        scale,
        cursor,
        background_overlays,
        foreground_overlays,
        space,
        blur_engine,
        pointer,
        visuals,
    } = ctx;
    let mut elements: Vec<CustomRenderElements> = Vec::new();

    if let Some(cursor) = cursor {
        elements.push(cursor);
    }

    elements.extend(render_layer_surfaces(
        renderer,
        output,
        scale,
        &[Layer::Overlay, Layer::Top],
        blur_engine,
    ));

    elements.extend(foreground_overlays);

    for window in space.elements().rev() {
        if let Some(location) = space.element_location(window) {
            elements.extend(render_window(
                renderer,
                window,
                location,
                scale,
                blur_engine,
                pointer,
                visuals,
            ));
        }
    }

    elements.extend(background_overlays);

    elements.extend(render_layer_surfaces(
        renderer,
        output,
        scale,
        &[Layer::Bottom, Layer::Background],
        blur_engine,
    ));

    elements
}
