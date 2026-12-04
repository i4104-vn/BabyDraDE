use crate::{
    engine::InputEngine,
    error::ImeError,
    model::{EngineId, EngineUpdate, KeyEvent, MethodId},
    registry::EngineRegistry,
    vi::{telex::TelexEngine, vni::VniEngine},
};

#[derive(Debug)]
pub struct VietnameseEngine {
    methods: EngineRegistry,
}

impl VietnameseEngine {
    pub fn new() -> Self {
        let mut methods = EngineRegistry::new();
        methods
            .register(Box::new(TelexEngine::new()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(VniEngine::new()))
            .expect("method identifiers are unique");
        Self { methods }
    }
}

impl Default for VietnameseEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl InputEngine for VietnameseEngine {
    fn id(&self) -> EngineId {
        EngineId::VI
    }

    fn display_name(&self) -> &'static str {
        "Vietnamese"
    }

    fn process(&mut self, event: KeyEvent) -> EngineUpdate {
        self.methods.process(event)
    }

    fn reset(&mut self) {
        self.methods.reset_active();
    }

    fn set_surrounding_text(&mut self, text: &str, cursor: u32) {
        self.methods.set_surrounding_text(text, cursor);
    }

    fn select_method(&mut self, method: MethodId) -> Result<(), ImeError> {
        self.methods
            .activate(method.engine_id())
            .map_err(|_| ImeError::UnknownMethod(method))
    }

    fn active_method(&self) -> Option<MethodId> {
        self.methods
            .active_id()
            .map(|id| MethodId::new(id.as_str()))
    }
}
