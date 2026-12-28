use super::context::SurfaceContext;
use super::LauncherState;
use crate::adapters::inbound::compositor::modules::render::buffer::render_pixels;
use crate::adapters::inbound::compositor::modules::render::CustomRenderElements;
use crate::adapters::inbound::compositor::overlays::launcher::search::buffer;
use crate::adapters::inbound::compositor::overlays::launcher::search::draw::draw_panel;
use crate::adapters::inbound::compositor::overlays::launcher::search::layout::SearchLayout;
use common::constants::launcher::SEARCH_BACKDROP_ALPHA;
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::element::{
            memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
            Kind,
        },
    },
    utils::{Physical, Point, Transform},
};

pub(super) fn render_search(state: &mut LauncherState, ctx: &SurfaceContext<'_>) {
    let layout = SearchLayout::compute(ctx.logical.0, ctx.logical.1, state.search.content_height());
    state.search.set_layout(layout);
    let search_region = buffer::panel_region(&layout, ctx.scale, ctx.screen.0, ctx.screen.1);
    let panel_key = state.search.panel_key(search_region);

    if state.search_panel_buffer.is_none() || state.search_panel_region != Some(search_region) {
        state.search_panel_buffer = Some(MemoryRenderBuffer::new(
            Fourcc::Argb8888,
            (search_region.2, search_region.3),
            1,
            Transform::Normal,
            None,
        ));
        state.search_panel_region = Some(search_region);
        state.search_panel_key = None;
    }

    if ctx.search_presence > 0.001 && state.search_panel_key.as_ref() != Some(&panel_key) {
        let search = &state.search;
        let presence = ctx.search_presence;
        if let Some(pixels) = render_pixels(
            search_region.2,
            search_region.3,
            ctx.scale,
            (search_region.0, search_region.1),
            |ctx| draw_panel(ctx, search, &layout, presence),
        ) {
            if let Some(buffer) = state.search_panel_buffer.as_mut() {
                let mut context = buffer.render();
                let uploaded = context.draw(|dst| {
                    if dst.len() != pixels.len() {
                        return Err(());
                    }
                    dst.copy_from_slice(&pixels);
                    Ok(buffer::buffer_damage(search_region.2, search_region.3))
                });
                if uploaded.is_ok() {
                    state.search_panel_key = Some(panel_key);
                }
            }
        }
    }

    let search_backdrop_size = (ctx.screen.0, ctx.screen.1);
    if ctx.search_presence > 0.001
        && (state.search_backdrop_buffer.is_none()
            || state.search_backdrop_size != Some(search_backdrop_size)
            || state.search_backdrop_key != Some(search_backdrop_size))
    {
        if let Some(pixels) = buffer::render_backdrop_pixels(
            ctx.screen.0,
            ctx.screen.1,
            ctx.scale,
            SEARCH_BACKDROP_ALPHA,
        ) {
            let mut buffer = MemoryRenderBuffer::new(
                Fourcc::Argb8888,
                search_backdrop_size,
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
                    Ok(buffer::buffer_damage(ctx.screen.0, ctx.screen.1))
                })
            };
            if uploaded.is_ok() {
                state.search_backdrop_buffer = Some(buffer);
                state.search_backdrop_size = Some(search_backdrop_size);
                state.search_backdrop_key = Some(search_backdrop_size);
            }
        }
    }
}

pub(super) fn collect_elements(
    state: &LauncherState,
    ctx: &mut SurfaceContext<'_>,
) -> Vec<CustomRenderElements> {
    let mut elements = Vec::with_capacity(4);
    if ctx.search_presence > 0.001 {
        if let Some(buffer) = state.search_panel_buffer.as_ref() {
            if let Ok(elem) = MemoryRenderBufferRenderElement::from_buffer(
                &mut *ctx.renderer,
                Point::<f64, Physical>::from((
                    f64::from(ctx.search_region.0),
                    f64::from(ctx.search_region.1),
                )),
                buffer,
                Some(ctx.search_presence as f32),
                None,
                None,
                Kind::Unspecified,
            ) {
                elements.push(CustomRenderElements::Memory(elem));
            }
        }
        if let Some(backdrop) = state.search_backdrop_buffer.as_ref() {
            if let Ok(elem) = MemoryRenderBufferRenderElement::from_buffer(
                &mut *ctx.renderer,
                Point::<f64, Physical>::from((0.0, 0.0)),
                backdrop,
                Some(ctx.search_presence as f32),
                None,
                None,
                Kind::Unspecified,
            ) {
                elements.push(CustomRenderElements::Memory(elem));
            }
        }
    }
    if ctx.dock_presence > 0.001 {
        if let Some(buffer) = state.buffer.as_ref() {
            if let Ok(elem) = MemoryRenderBufferRenderElement::from_buffer(
                &mut *ctx.renderer,
                Point::<f64, Physical>::from((
                    f64::from(ctx.region.0) + ctx.dock_slide_x * ctx.scale.x,
                    f64::from(ctx.region.1),
                )),
                buffer,
                Some(ctx.dock_presence as f32),
                None,
                None,
                Kind::Unspecified,
            ) {
                elements.push(CustomRenderElements::Memory(elem));
            }
        }
        if let Some(backdrop) = state.backdrop_buffer.as_ref() {
            if let Ok(elem) = MemoryRenderBufferRenderElement::from_buffer(
                &mut *ctx.renderer,
                Point::<f64, Physical>::from((0.0, 0.0)),
                backdrop,
                Some(ctx.dock_presence as f32),
                None,
                None,
                Kind::Unspecified,
            ) {
                elements.push(CustomRenderElements::Memory(elem));
            }
        }
    }
    elements
}
