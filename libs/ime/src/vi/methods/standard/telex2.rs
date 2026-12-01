use bamboo_core::InputMethodPreset;

use crate::{
    model::MethodId,
    vi::preset::{MethodSource, PresetEngine},
};

pub(crate) fn engine() -> PresetEngine {
    PresetEngine::new(
        MethodId::TELEX_2,
        MethodSource::Preset(InputMethodPreset::Telex2),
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
    fn composes_telex2_doubled_vowels_and_brackets() {
        let mut im = engine();
        assert_eq!(press(&mut im, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut im, 'a').preedit.as_deref(), Some("â"));
        let update = press(&mut im, '[');
        assert_eq!(update.preedit.as_deref(), Some("âơ"));
        let mut stroke = engine();
        assert_eq!(press(&mut stroke, 'd').preedit.as_deref(), Some("d"));
        assert_eq!(press(&mut stroke, 'd').preedit.as_deref(), Some("đ"));
    }
}
