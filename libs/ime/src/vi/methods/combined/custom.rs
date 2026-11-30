use std::sync::{Arc, Mutex};

use crate::{
    model::MethodId,
    vi::preset::{MethodSource, PresetEngine},
};

pub(crate) fn engine(rules: Arc<Mutex<Vec<(String, String)>>>) -> PresetEngine {
    PresetEngine::new(MethodId::CUSTOM, MethodSource::Custom(rules))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use crate::{engine::InputEngine, model::KeyEvent};

    use super::engine;

    fn press(engine: &mut crate::vi::preset::PresetEngine, key: char) -> crate::EngineUpdate {
        engine.process(KeyEvent::pressed(key.into()))
    }

    #[test]
    fn uses_current_custom_rules() {
        let rules = Arc::new(Mutex::new(Vec::new()));
        let mut im = engine(Arc::clone(&rules));
        assert_eq!(press(&mut im, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut im, 's').preedit.as_deref(), Some("as"));

        rules
            .lock()
            .expect("rules lock poisoned")
            .push(("s".into(), "DauSac".into()));
        let mut configured = engine(Arc::clone(&rules));
        assert_eq!(press(&mut configured, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut configured, 's').preedit.as_deref(), Some("á"));
    }
}
