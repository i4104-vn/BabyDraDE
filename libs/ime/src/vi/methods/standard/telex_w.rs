use bamboo_core::InputMethodPreset;

use crate::{
    model::MethodId,
    vi::preset::{MethodSource, PresetEngine},
};

pub(crate) fn engine() -> PresetEngine {
    PresetEngine::new(
        MethodId::TELEX_W,
        MethodSource::Preset(InputMethodPreset::TelexW),
    )
}

#[cfg(test)]
mod tests {
    use crate::{engine::InputEngine, model::KeyEvent};

    use super::engine;

    fn press(engine: &mut crate::vi::preset::PresetEngine, key: char) -> crate::EngineUpdate {
        engine.process(KeyEvent::pressed(key.into()))
    }

    #[test]
    fn composes_telex_w_marks() {
        let mut im = engine();
        assert_eq!(press(&mut im, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut im, 'a').preedit.as_deref(), Some("â"));
        assert_eq!(press(&mut im, 's').preedit.as_deref(), Some("ấ"));
        let mut horn = engine();
        assert_eq!(press(&mut horn, 'w').preedit.as_deref(), Some("ư"));
    }
}
