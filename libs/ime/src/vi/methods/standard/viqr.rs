use bamboo_core::InputMethodPreset;

use crate::{
    model::MethodId,
    vi::preset::{MethodSource, PresetEngine},
};

pub(crate) fn engine() -> PresetEngine {
    PresetEngine::new(
        MethodId::VIQR,
        MethodSource::Preset(InputMethodPreset::Viqr),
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
    fn composes_viqr_marks() {
        let mut im = engine();
        // The VIQR preset maps `^` to a circumflex and `'` to the acute tone.
        assert_eq!(press(&mut im, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut im, '^').preedit.as_deref(), Some("â"));
        assert_eq!(press(&mut im, '\'').preedit.as_deref(), Some("ấ"));
        let update = press(&mut im, ' ');
        assert_eq!(update.commit.as_deref(), Some("ấ"));
        assert!(update.forward);
    }
}
