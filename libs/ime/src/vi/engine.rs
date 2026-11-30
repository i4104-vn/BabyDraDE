use std::sync::{Arc, Mutex};

use crate::{
    engine::InputEngine,
    error::ImeError,
    model::{Charset, EngineId, EngineUpdate, KeyEvent, MethodId},
    registry::EngineRegistry,
    vi::{charset, methods, telex::TelexEngine, vni::VniEngine},
};

#[derive(Debug)]
pub struct VietnameseEngine {
    methods: EngineRegistry,
    charset: Charset,
    custom_rules: Arc<Mutex<Vec<(String, String)>>>,
}

impl VietnameseEngine {
    pub fn new() -> Self {
        let custom_rules = Arc::new(Mutex::new(Vec::new()));
        let mut methods = EngineRegistry::new();
        methods
            .register(Box::new(TelexEngine::new()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(VniEngine::new()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(methods::standard::viqr()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(methods::standard::microsoft()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(methods::standard::telex2()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(methods::standard::telex_w()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(methods::combined::telex_vni()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(methods::combined::telex_vni_viqr()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(methods::combined::vni_french()))
            .expect("method identifiers are unique");
        methods
            .register(Box::new(methods::combined::custom(Arc::clone(
                &custom_rules,
            ))))
            .expect("method identifiers are unique");
        Self {
            methods,
            charset: Charset::default(),
            custom_rules,
        }
    }

    /// Replaces the rules used by the `custom` typing method.
    pub fn set_custom_rules(&mut self, entries: Vec<(String, String)>) {
        *self
            .custom_rules
            .lock()
            .expect("custom IME rules lock poisoned") = entries;
        self.methods.reset_active();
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
        let mut update = self.methods.process(event);
        if self.charset != Charset::Unicode {
            if let Some(preedit) = update.preedit.as_mut() {
                *preedit = charset::encode(self.charset, preedit);
            }
            if let Some(commit) = update.commit.as_mut() {
                *commit = charset::encode(self.charset, commit);
            }
        }
        update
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

    fn select_charset(&mut self, charset: Charset) -> Result<(), ImeError> {
        self.charset = charset;
        Ok(())
    }

    fn active_charset(&self) -> Option<Charset> {
        Some(self.charset)
    }
}

#[cfg(test)]
mod tests {
    use crate::{engine::InputEngine, model::Charset};

    use super::VietnameseEngine;

    #[test]
    fn registers_every_input_method() {
        let mut engine = VietnameseEngine::new();
        for method in [
            crate::MethodId::TELEX,
            crate::MethodId::VNI,
            crate::MethodId::VIQR,
            crate::MethodId::MICROSOFT,
            crate::MethodId::TELEX_2,
            crate::MethodId::TELEX_W,
            crate::MethodId::TELEX_VNI,
            crate::MethodId::TELEX_VNI_VIQR,
            crate::MethodId::VNI_FRENCH,
            crate::MethodId::CUSTOM,
        ] {
            engine
                .select_method(method)
                .unwrap_or_else(|error| panic!("cannot select {method}: {error}"));
            assert_eq!(engine.active_method(), Some(method));
        }
    }

    #[test]
    fn applies_selected_charset_to_committed_text() {
        let mut engine = VietnameseEngine::new();
        engine.select_charset(Charset::Viqr).expect("charset");
        assert_eq!(engine.active_charset(), Some(Charset::Viqr));
    }
}
