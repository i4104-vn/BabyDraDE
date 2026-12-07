use crate::adapters::inbound::compositor::modules::shell::launcher::search::SearchRegion;
use crate::adapters::inbound::compositor::modules::shell::launcher::BufferRegion;
use smithay::backend::renderer::glow::GlowRenderer;
use smithay::utils::Scale;

pub(super) struct SurfaceContext<'a> {
    pub renderer: &'a mut GlowRenderer,
    pub scale: Scale<f64>,
    pub screen: (i32, i32),
    pub logical: (f64, f64),
    pub search_presence: f64,
    pub dock_presence: f64,
    pub search_tick: u64,
    pub search_region: SearchRegion,
    pub region: BufferRegion,
}
