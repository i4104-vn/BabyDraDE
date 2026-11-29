
use std::time::Instant;

use smithay::backend::renderer::element::memory::MemoryRenderBuffer;

pub(crate) type RenderKey = (Instant, usize, Option<usize>, usize, u64, u64, u64, u64);

#[derive(Default)]
pub(crate) struct SwitcherOverlay {
    pub(crate) fg_buffer: Option<MemoryRenderBuffer>,
    pub(crate) fg_region: Option<(i32, i32, i32, i32)>,
    pub(crate) last_rendered: Option<RenderKey>,
    pub(crate) backdrop_buffer: Option<MemoryRenderBuffer>,
    pub(crate) backdrop_size: Option<(i32, i32)>,
    pub(crate) backdrop_tick: Option<u64>,
}
