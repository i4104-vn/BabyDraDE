use crate::{
    engine::InputEngine,
    model::{EngineId, EngineUpdate, KeyEvent},
};

#[derive(Debug, Default)]
pub struct EnglishEngine;

impl EnglishEngine {
    pub fn new() -> Self {
        Self
    }
}

impl InputEngine for EnglishEngine {
    fn id(&self) -> EngineId {
        EngineId::EN
    }

    fn display_name(&self) -> &'static str {
        "English"
    }

    fn process(&mut self, _event: KeyEvent) -> EngineUpdate {
        EngineUpdate::forward()
    }

    fn reset(&mut self) {}
}
