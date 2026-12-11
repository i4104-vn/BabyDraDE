use super::elements::{render_layer_surfaces, render_window, CustomRenderElements};
use crate::adapters::inbound::compositor::modules::blur::BlurEngine;
pub(crate) use crate::adapters::inbound::compositor::modules::render::models::FrameContext;
use smithay::{
    backend::renderer::glow::GlowRenderer,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    wayland::shell::wlr_layer::Layer,
};
use std::sync::{Arc, Mutex, MutexGuard};

pub(crate) fn lock_blur_engine(lock: &Arc<Mutex<BlurEngine>>) -> MutexGuard<'_, BlurEngine> {
    lock.lock().unwrap_or_else(|poisoned| {
        tracing::warn!("recovering poisoned blur engine lock");
        poisoned.into_inner()
    })
}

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

    let fullscreen_active = space.elements_for_output(output).any(|window| {
        window.toplevel().is_some_and(|toplevel| {
            toplevel
                .current_state()
                .states
                .contains(xdg_toplevel::State::Fullscreen)
        })
    });
    let (top_layers, bottom_layers): (&[Layer], &[Layer]) = if fullscreen_active {
        (
            &[Layer::Overlay],
            &[Layer::Top, Layer::Bottom, Layer::Background],
        )
    } else {
        (
            &[Layer::Overlay, Layer::Top],
            &[Layer::Bottom, Layer::Background],
        )
    };

    elements.extend(render_layer_surfaces(
        renderer,
        output,
        scale,
        top_layers,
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
        bottom_layers,
        blur,
        blur_engine,
    ));

    elements
}
