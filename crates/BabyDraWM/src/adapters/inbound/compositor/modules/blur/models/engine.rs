use super::super::config::BlurParams;
use super::super::pipeline::{BlurCache, BlurPipeline};
use smithay::backend::renderer::element::Id;
use std::collections::HashMap;

pub(crate) struct BlurEngine {
    pub(crate) params: BlurParams,
    pub(in crate::adapters::inbound::compositor::modules::blur) rules_lower: Vec<String>,
    pub(in crate::adapters::inbound::compositor::modules::blur) pipeline: Option<BlurPipeline>,
    pub(in crate::adapters::inbound::compositor::modules::blur) pipeline_failed: bool,
    pub(in crate::adapters::inbound::compositor::modules::blur) backdrops:
        HashMap<Id, Option<BlurCache>>,
    pub(in crate::adapters::inbound::compositor::modules::blur) expired_ids: Vec<Id>,
    pub(in crate::adapters::inbound::compositor::modules::blur) evict_candidates: Vec<(u64, Id)>,
    pub(in crate::adapters::inbound::compositor::modules::blur) frame: u64,
}

impl std::fmt::Debug for BlurEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlurEngine")
            .field("params", &self.params)
            .field("has_pipeline", &self.pipeline.is_some())
            .field("pipeline_failed", &self.pipeline_failed)
            .field("cached_backdrops", &self.backdrops.len())
            .finish()
    }
}

impl Default for BlurEngine {
    fn default() -> Self {
        Self::new()
    }
}
