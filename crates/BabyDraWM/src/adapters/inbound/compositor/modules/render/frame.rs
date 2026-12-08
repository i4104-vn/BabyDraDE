use super::elements::{
    blur_engine as lock_blur_engine, render_layer_surfaces, render_window, CustomRenderElements,
};
pub(crate) use crate::adapters::inbound::compositor::modules::render::models::FrameContext;
use smithay::{backend::renderer::glow::GlowRenderer, wayland::shell::wlr_layer::Layer};

pub(crate) fn compose_frame(
    renderer: &mut GlowRenderer,
    ctx: FrameContext<'_>,
) -> Vec<CustomRenderElements> {
    let FrameContext {
        output,
        scale,
        cursor,
        below_windows,
        above_windows,
        space,
        blur_engine,
        pointer,
        visuals,
    } = ctx;
    let mut elements: Vec<CustomRenderElements> = Vec::new();
    let blur = blur_engine.map(|engine| lock_blur_engine(engine));
    let blur = blur.as_deref();

    if let Some(cursor) = cursor {
        elements.push(cursor);
    }

    elements.extend(render_layer_surfaces(
        renderer,
        output,
        scale,
        &[Layer::Overlay, Layer::Top],
        blur,
        blur_engine,
    ));

    elements.extend(below_windows);
    elements.extend(above_windows);

    for window in space.elements().rev() {
        if let Some(location) = space.element_location(window) {
            elements.extend(render_window(
                renderer,
                window,
                location,
                scale,
                blur,
                blur_engine,
                pointer,
                visuals,
            ));
        }
    }

    elements.extend(render_layer_surfaces(
        renderer,
        output,
        scale,
        &[Layer::Bottom, Layer::Background],
        blur,
        blur_engine,
    ));

    elements
}
