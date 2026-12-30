use super::super::pipeline::{BlurCache, BlurPipeline};
use super::BlurEngine;
use common::constants::{BLUR_CACHE_LIFETIME, MAX_BLUR_CACHE_BYTES};
use smithay::{
    backend::renderer::element::Id,
    utils::{Physical, Rectangle},
};
use tracing::error;

impl BlurEngine {
    pub(crate) fn init_pipeline(&mut self, gl: &glow::Context) {
        if self.pipeline.is_some() || self.pipeline_failed {
            return;
        }
        // SAFETY: `gl` is a live OpenGL ES/GL context bound on the active compositor render thread.
        unsafe {
            match BlurPipeline::new(gl) {
                Ok(p) => self.pipeline = Some(p),
                Err(err) => {
                    error!("Failed to initialize BabyDraDE BlurPipeline: {err}");
                    self.pipeline_failed = true;
                }
            }
        }
    }

    pub(crate) fn render_blur(
        &mut self,
        gl: &glow::Context,
        id: &Id,
        dst: Rectangle<i32, Physical>,
        corner_radius: f32,
        projection: [f32; 9],
    ) {
        if !self.params.enabled || self.pipeline_failed {
            return;
        }

        if self.pipeline.is_none() {
            self.init_pipeline(gl);
            if self.pipeline.is_none() {
                return;
            }
        }

        let Some(mut pipeline) = self.pipeline.take() else {
            return;
        };

        let frame = self.frame;
        self.frame = self.frame.wrapping_add(1);

        if !self.backdrops.contains_key(id) {
            // SAFETY: `gl` is bound to the current render thread context.
            let cache = match unsafe { BlurCache::new(gl) } {
                Ok(cache) => Some(cache),
                Err(err) => {
                    error!("Failed to create the BabyDraDE blur cache: {err}");
                    None
                }
            };
            self.backdrops.insert(id.clone(), cache);
        }

        let Some(Some(cache)) = self.backdrops.get_mut(id) else {
            self.pipeline = Some(pipeline);
            return;
        };
        cache.last_used = frame;

        // SAFETY: `gl` is current and `cache` belongs to the same GL context.
        unsafe {
            pipeline.render_blur(gl, dst, corner_radius, projection, &self.params, cache);
        }

        self.pipeline = Some(pipeline);

        self.prune_caches(gl, id, frame);
    }

    fn prune_caches(&mut self, gl: &glow::Context, keep: &Id, frame: u64) {
        self.expired_ids.clear();
        for (id, cache) in &self.backdrops {
            let last_used = cache.as_ref().map_or(0, |cache| cache.last_used);
            if frame.saturating_sub(last_used) >= BLUR_CACHE_LIFETIME {
                self.expired_ids.push(id.clone());
            }
        }

        for id in self.expired_ids.drain(..) {
            if let Some(Some(mut cache)) = self.backdrops.remove(&id) {
                // SAFETY: `cache` was created on this active `gl` context.
                unsafe { cache.release(gl) };
            }
        }

        let mut total: usize = self
            .backdrops
            .values()
            .filter_map(|cache| cache.as_ref())
            .map(|cache| cache.bytes)
            .sum();
        if total <= MAX_BLUR_CACHE_BYTES {
            return;
        }

        self.evict_candidates.clear();
        self.evict_candidates.extend(
            self.backdrops.iter().filter_map(|(id, cache)| {
                cache.as_ref().map(|cache| (cache.last_used, id.clone()))
            }),
        );
        self.evict_candidates
            .sort_by_key(|(last_used, _)| *last_used);

        for (_, id) in &self.evict_candidates {
            if total <= MAX_BLUR_CACHE_BYTES {
                break;
            }
            if id == keep {
                continue;
            }
            if let Some(Some(mut cache)) = self.backdrops.remove(id) {
                total = total.saturating_sub(cache.bytes);
                // SAFETY: `cache` was created on this active `gl` context.
                unsafe { cache.release(gl) };
            }
        }
    }
}
