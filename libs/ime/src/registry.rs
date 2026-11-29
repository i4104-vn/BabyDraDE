use crate::{
    engine::InputEngine,
    error::ImeError,
    model::{EngineId, EngineUpdate, KeyEvent, MethodId},
};

#[derive(Debug, Default)]
pub struct EngineRegistry {
    engines: Vec<Box<dyn InputEngine>>,
    active: Option<usize>,
}

impl EngineRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, engine: Box<dyn InputEngine>) -> Result<(), ImeError> {
        let id = engine.id();
        if self.engines.iter().any(|item| item.id() == id) {
            return Err(ImeError::DuplicateEngine(id));
        }
        if self.engines.is_empty() {
            self.active = Some(0);
        }
        self.engines.push(engine);
        Ok(())
    }

    pub fn activate(&mut self, id: EngineId) -> Result<(), ImeError> {
        let index = self
            .engines
            .iter()
            .position(|item| item.id() == id)
            .ok_or(ImeError::UnknownEngine(id))?;
        if let Some(previous) = self.active.replace(index) {
            self.engines[previous].reset();
        }
        Ok(())
    }

    pub fn active(&self) -> Option<&dyn InputEngine> {
        self.active
            .and_then(|index| self.engines.get(index))
            .map(|engine| engine.as_ref())
    }

    pub fn active_id(&self) -> Option<EngineId> {
        self.active().map(|engine| engine.id())
    }

    pub fn ids(&self) -> impl Iterator<Item = EngineId> + '_ {
        self.engines.iter().map(|engine| engine.id())
    }

    pub fn select_method(&mut self, language: EngineId, method: MethodId) -> Result<(), ImeError> {
        let index = self
            .engines
            .iter()
            .position(|item| item.id() == language)
            .ok_or(ImeError::UnknownEngine(language))?;
        self.engines[index].select_method(method)
    }

    pub fn process(&mut self, event: KeyEvent) -> EngineUpdate {
        match self.active {
            Some(index) => self.engines[index].process(event),
            None => EngineUpdate::forward(),
        }
    }

    pub fn reset_active(&mut self) {
        if let Some(index) = self.active {
            self.engines[index].reset();
        }
    }

    pub fn set_surrounding_text(&mut self, text: &str, cursor: u32) {
        if let Some(index) = self.active {
            self.engines[index].set_surrounding_text(text, cursor);
        }
    }
}

#[cfg(test)]
mod tests {
    #[derive(Debug)]
    struct StubEngine {
        id: super::EngineId,
        resets: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl super::InputEngine for StubEngine {
        fn id(&self) -> super::EngineId {
            self.id
        }

        fn display_name(&self) -> &'static str {
            "stub"
        }

        fn process(&mut self, _event: super::KeyEvent) -> super::EngineUpdate {
            super::EngineUpdate::default()
        }

        fn reset(&mut self) {
            self.resets
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }

    fn stub(
        id: &'static str,
        resets: &std::sync::Arc<std::sync::atomic::AtomicUsize>,
    ) -> Box<dyn super::InputEngine> {
        Box::new(StubEngine {
            id: super::EngineId::new(id),
            resets: std::sync::Arc::clone(resets),
        })
    }

    fn event() -> super::KeyEvent {
        super::KeyEvent {
            sym: 0x61,
            state: crate::model::KeyState::Press,
            modifiers: crate::model::Modifiers::default(),
        }
    }

    #[test]
    fn first_registered_engine_becomes_active() {
        let mut registry = super::EngineRegistry::new();
        let resets = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        assert!(registry.active_id().is_none());

        registry
            .register(stub("first", &resets))
            .expect("first is unique");

        assert_eq!(registry.active_id(), Some(super::EngineId::new("first")));
    }

    #[test]
    fn duplicate_registration_is_rejected() {
        let mut registry = super::EngineRegistry::new();
        let resets = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        registry
            .register(stub("same", &resets))
            .expect("first is unique");

        assert_eq!(
            registry.register(stub("same", &resets)),
            Err(super::ImeError::DuplicateEngine(super::EngineId::new(
                "same"
            )))
        );
        assert_eq!(registry.ids().count(), 1);
    }

    #[test]
    fn activation_resets_the_previous_engine() {
        let mut registry = super::EngineRegistry::new();
        let first = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let second = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        registry.register(stub("a", &first)).expect("a is unique");
        registry.register(stub("b", &second)).expect("b is unique");

        registry
            .activate(super::EngineId::new("b"))
            .expect("b exists");

        assert_eq!(registry.active_id(), Some(super::EngineId::new("b")));
        assert_eq!(first.load(std::sync::atomic::Ordering::Relaxed), 1);
        assert_eq!(second.load(std::sync::atomic::Ordering::Relaxed), 0);
    }

    #[test]
    fn unknown_engine_is_rejected() {
        let mut registry = super::EngineRegistry::new();

        assert_eq!(
            registry.activate(super::EngineId::new("missing")),
            Err(super::ImeError::UnknownEngine(super::EngineId::new(
                "missing"
            )))
        );
    }

    #[test]
    fn select_method_rejects_unknown_language() {
        let mut registry = super::EngineRegistry::new();

        assert_eq!(
            registry.select_method(super::EngineId::new("missing"), super::MethodId::TELEX),
            Err(super::ImeError::UnknownEngine(super::EngineId::new(
                "missing"
            )))
        );
    }

    #[test]
    fn empty_registry_forwards_keys() {
        let mut registry = super::EngineRegistry::new();

        assert_eq!(registry.process(event()), super::EngineUpdate::forward());
    }
}
