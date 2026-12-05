use crate::{
    engine::InputEngine,
    error::ImeError,
    model::{Charset, EngineId, EngineUpdate, KeyEvent, MethodId},
};

#[derive(Debug, Default)]
pub struct EngineRegistry {
    engines: Vec<Box<dyn InputEngine>>,
    active: Option<usize>,
    bypassed: bool,
}

impl EngineRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_bypass(&mut self, bypass: bool) {
        if self.bypassed == bypass {
            return;
        }
        if bypass {
            self.reset_active();
        }
        self.bypassed = bypass;
    }

    pub fn is_bypassed(&self) -> bool {
        self.bypassed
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
        if self.bypassed {
            return EngineUpdate::forward();
        }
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

    pub fn select_charset(&mut self, charset: Charset) -> Result<(), ImeError> {
        match self.active {
            Some(index) => self.engines[index].select_charset(charset),
            None => Err(ImeError::UnsupportedCharset(charset)),
        }
    }

    pub fn active_charset(&self) -> Option<Charset> {
        self.active().and_then(|engine| engine.active_charset())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;

    use super::EngineRegistry;
    use crate::{
        engine::InputEngine,
        model::{EngineId, EngineUpdate, KeyEvent},
    };

    #[derive(Debug, Default)]
    struct ComposingEngine {
        processed: Arc<AtomicUsize>,
        composing: Arc<AtomicBool>,
    }

    impl InputEngine for ComposingEngine {
        fn id(&self) -> EngineId {
            EngineId::new("test")
        }

        fn display_name(&self) -> &'static str {
            "Test composing engine"
        }

        fn process(&mut self, _event: KeyEvent) -> EngineUpdate {
            self.processed.fetch_add(1, Ordering::Relaxed);
            self.composing.store(true, Ordering::Relaxed);
            EngineUpdate {
                preedit: Some("việt".to_owned()),
                ..EngineUpdate::default()
            }
        }

        fn reset(&mut self) {
            self.composing.store(false, Ordering::Relaxed);
        }
    }

<<<<<<< HEAD
    fn registry_with_engine() -> (
        EngineRegistry,
        Arc<AtomicUsize>,
        Arc<AtomicBool>,
    ) {
=======
    fn registry_with_engine() -> (EngineRegistry, Arc<AtomicUsize>, Arc<AtomicBool>) {
>>>>>>> refs/remotes/origin/main
        let mut registry = EngineRegistry::new();
        let engine = ComposingEngine::default();
        let processed = Arc::clone(&engine.processed);
        let composing = Arc::clone(&engine.composing);
        registry
            .register(Box::new(engine))
            .expect("test engine registers once");
        (registry, processed, composing)
    }

    #[test]
    fn bypass_forwards_keys_without_composing_or_changing_engine() {
        let (mut registry, processed, composing) = registry_with_engine();
        let active = registry.active_id();

        registry.set_bypass(true);
        assert!(registry.is_bypassed());
        assert_eq!(registry.active_id(), active);
        assert!(!composing.load(Ordering::Relaxed));

        let update = registry.process(KeyEvent::pressed('a' as u32));
        assert!(update.forward);
        assert!(update.preedit.is_none());
        assert!(update.commit.is_none());
        assert_eq!(processed.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn enabling_bypass_discards_the_pending_syllable() {
        let (mut registry, processed, composing) = registry_with_engine();

        registry.process(KeyEvent::pressed('v' as u32));
        assert!(composing.load(Ordering::Relaxed));

        registry.set_bypass(true);
        assert!(!composing.load(Ordering::Relaxed));

        let update = registry.process(KeyEvent::pressed('i' as u32));
        assert!(update.forward);
        assert!(update.preedit.is_none());
        assert_eq!(processed.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn lifting_bypass_restores_composition_with_the_same_engine() {
        let (mut registry, processed, composing) = registry_with_engine();

        registry.set_bypass(true);
        registry.set_bypass(false);
        assert!(!registry.is_bypassed());

        let update = registry.process(KeyEvent::pressed('v' as u32));
        assert_eq!(update.preedit.as_deref(), Some("việt"));
        assert!(!update.forward);
        assert_eq!(processed.load(Ordering::Relaxed), 1);
        assert!(composing.load(Ordering::Relaxed));
    }
}
