use super::context::SurfaceContext;
use super::surface::{collect_elements, render_search};
use super::LauncherState;
use crate::adapters::inbound::compositor::modules::render::buffer::render_pixels;
use crate::adapters::inbound::compositor::modules::render::CustomRenderElements;
use crate::adapters::inbound::compositor::overlays::launcher::backdrop::{
    buffer_damage, physical_region, render_backdrop, BackdropContext,
};
use crate::adapters::inbound::compositor::overlays::launcher::render::{
    draw_scene, DockSceneContext,
};
use crate::adapters::inbound::compositor::overlays::launcher::search::buffer::panel_region;
use crate::adapters::inbound::compositor::overlays::launcher::search::layout::SearchLayout;
use crate::adapters::inbound::compositor::overlays::launcher::{
    BACKDROP_WIDTH_MIN, BACKDROP_WIDTH_RATIO,
};
use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    utils::{Scale, Transform},
};
use std::time::Instant;
use ui_kit::components::dock::DockSide;

impl LauncherState {
    pub(crate) fn render(
        &mut self,
        renderer: &mut smithay::backend::renderer::glow::GlowRenderer,
        output_size: (i32, i32),
        scale: Scale<f64>,
    ) -> Vec<CustomRenderElements> {
        if !self.visible || self.apps.is_empty() {
            return Vec::new();
        }

        self.dock.tick_key_repeat(self.apps.len());
        if self.dock.is_closing() && !self.dock.animation.presence_animating() {
            self.finish_close();
            return Vec::new();
        }

        let apps = &self.apps;
        self.search.sync(apps);

        let (screen_w, screen_h) = (output_size.0.max(1), output_size.1.max(1));
        let logical_w = (f64::from(screen_w) / scale.x).max(1.0);
        let logical_h = (f64::from(screen_h) / scale.y).max(1.0);
        self.center_y = logical_h / 2.0;

        let now = Instant::now();
        let dock_frame = self.dock.animation_frame_at(now);
        let search_presence = self.search.presence();
        let dock_presence = (dock_frame.opacity * (1.0 - search_presence)).clamp(0.0, 1.0);

        let panel = self.panel();
        let region = physical_region(&panel, scale, screen_w, screen_h);
        let slide_x = self.dock.slide_offset_at(DockSide::Left, now);
        let position = dock_frame.transform.translate_x;
        let highlight_position = dock_frame.transform.translate_y;
        let selected = self.dock.display_selected();
        let key = (
            self.apps.len(),
            selected,
            position.to_bits(),
            highlight_position.to_bits(),
            region,
        );

        if self.buffer.is_none() || self.region != Some(region) {
            self.buffer = Some(MemoryRenderBuffer::new(
                Fourcc::Argb8888,
                (region.2, region.3),
                1,
                Transform::Normal,
                None,
            ));
            self.region = Some(region);
            self.cache_key = None;
        }

        if dock_presence > 0.001 && self.cache_key != Some(key) {
            let apps = &self.apps;
            if let Some(pixels) =
                render_pixels(region.2, region.3, scale, (region.0, region.1), |ctx| {
                    draw_scene(
                        ctx,
                        &DockSceneContext {
                            apps,
                            panel: &panel,
                            position,
                            highlight_position,
                            selected,
                            logical_w,
                        },
                    )
                })
            {
                if let Some(buffer) = self.buffer.as_mut() {
                    let mut context = buffer.render();
                    let uploaded = context.draw(|dst| {
                        if dst.len() != pixels.len() {
                            return Err(());
                        }
                        dst.copy_from_slice(&pixels);
                        Ok(buffer_damage(region.2, region.3))
                    });
                    if uploaded.is_ok() {
                        self.cache_key = Some(key);
                    }
                }
            }
        }

        let gradient_w = (logical_w * BACKDROP_WIDTH_RATIO)
            .max(BACKDROP_WIDTH_MIN)
            .min(logical_w);
        let backdrop_w = ((gradient_w * scale.x).ceil() as i32).clamp(1, screen_w);
        let backdrop_size = (backdrop_w, screen_h);
        let backdrop_key = backdrop_size;
        if self.backdrop_buffer.is_none()
            || self.backdrop_size != Some(backdrop_size)
            || self.backdrop_cache_key != Some(backdrop_key)
        {
            if let Some(pixels) = render_backdrop(&BackdropContext {
                width: backdrop_w,
                height: screen_h,
                scale,
                gradient_w,
                presence: 1.0,
                gradient_from_right: false,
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
                        Ok(buffer_damage(backdrop_w, screen_h))
                    })
                };
                if uploaded.is_ok() {
                    self.backdrop_buffer = Some(buffer);
                    self.backdrop_size = Some(backdrop_size);
                    self.backdrop_cache_key = Some(backdrop_key);
                }
            }
        }

        let layout = SearchLayout::compute(logical_w, logical_h, self.search.content_height());
        self.search.set_layout(layout);
        let search_region = panel_region(&layout, scale, screen_w, screen_h);

        let mut ctx = SurfaceContext {
            renderer,
            scale,
            screen: (screen_w, screen_h),
            logical: (logical_w, logical_h),
            search_presence,
            dock_presence,
            dock_slide_x: slide_x,
            search_region,
            region,
        };
        render_search(self, &ctx);
        collect_elements(self, &mut ctx)
    }
}
