use bamboo_core::InputMethodPreset;

use crate::{
    model::MethodId,
    vi::preset::{MethodSource, PresetEngine},
};

pub(crate) fn engine() -> PresetEngine {
    PresetEngine::new(
        MethodId::MICROSOFT,
        MethodSource::Preset(InputMethodPreset::MicrosoftLayout),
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
    fn composes_microsoft_layout_marks() {
        let mut im = engine();
        // Microsoft layout appends `ă` for `1` and marks the last vowel for `8`.
        assert_eq!(press(&mut im, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut im, '1').preedit.as_deref(), Some("aă"));
        assert_eq!(press(&mut im, '8').preedit.as_deref(), Some("aắ"));
        let update = press(&mut im, ' ');
        assert_eq!(update.commit.as_deref(), Some("aắ"));
        assert!(update.forward);
    }
}
