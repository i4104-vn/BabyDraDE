use super::models::{Cursor, CursorFrameBuffer, LoadedCursor};
use crate::adapters::inbound::compositor::modules::render::CustomRenderElements;
use smithay::{
    backend::renderer::{
        element::{memory::MemoryRenderBufferRenderElement, Kind},
        glow::GlowRenderer,
    },
    utils::{Logical, Point, Scale},
};

impl LoadedCursor {
    fn frame_at(&self, elapsed_ms: u64) -> &CursorFrameBuffer {
        if self.frames.len() <= 1 || self.total_delay_ms == 0 {
            return &self.frames[0];
        }
        let mut remaining = elapsed_ms % self.total_delay_ms;
        for frame in &self.frames {
            let delay = u64::from(frame.delay_ms.max(1));
            if remaining < delay {
                return frame;
            }
            remaining -= delay;
        }
        &self.frames[0]
    }
}

impl Cursor {
    pub(crate) fn element(
        &self,
        renderer: &mut GlowRenderer,
        pos: Point<f64, Logical>,
        scale: Scale<f64>,
    ) -> Option<CustomRenderElements> {
        let loaded = self.cache.get(&self.current).unwrap_or(&self.fallback);
        let elapsed_ms = u64::try_from(self.anim_started_at.elapsed().as_millis()).unwrap_or(0);
        let cursor = loaded.frame_at(elapsed_ms);

        let phys_pos = pos.to_physical_precise_round(scale) - cursor.hotspot;
        MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            phys_pos.to_f64(),
            &cursor.buffer,
            None,
            None,
            None,
            Kind::Cursor,
        )
        .ok()
        .map(CustomRenderElements::Memory)
    }
}
