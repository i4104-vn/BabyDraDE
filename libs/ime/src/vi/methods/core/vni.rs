use bamboo_core::InputMethodPreset;

use crate::{
    model::MethodId,
    vi::preset::{MethodSource, PresetEngine},
};

pub(crate) fn engine() -> PresetEngine {
    PresetEngine::new(MethodId::VNI, MethodSource::Preset(InputMethodPreset::Vni))
}

#[cfg(test)]
mod tests {
    use crate::{engine::InputEngine, model::KeyEvent};

    use super::engine;

    fn press(engine: &mut crate::vi::preset::PresetEngine, key: char) -> crate::EngineUpdate {
        engine.process(KeyEvent::pressed(key.into()))
    }

    #[test]
    fn composes_and_commits_a_syllable() {
        let mut im = engine();
        for (key, expected) in [('h', "h"), ('o', "ho"), ('a', "hoa"), ('1', "hóa")] {
            assert_eq!(press(&mut im, key).preedit.as_deref(), Some(expected));
        }
        let update = press(&mut im, ' ');
        assert_eq!(update.commit.as_deref(), Some("hóa"));
        assert!(update.forward);
    }
}
