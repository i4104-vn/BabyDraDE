use bamboo_core::InputMethodPreset;

use crate::{
    model::MethodId,
    vi::preset::{MethodSource, PresetEngine},
};

pub(crate) fn engine() -> PresetEngine {
    PresetEngine::new(
        MethodId::TELEX_VNI,
        MethodSource::Preset(InputMethodPreset::TelexVni),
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
    fn accepts_both_telex_and_vni_keys() {
        let mut telex = engine();
        assert_eq!(press(&mut telex, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut telex, 'a').preedit.as_deref(), Some("â"));

        let mut vni = engine();
        assert_eq!(press(&mut vni, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut vni, '1').preedit.as_deref(), Some("á"));
        let update = press(&mut vni, ' ');
        assert_eq!(update.commit.as_deref(), Some("á"));
        assert!(update.forward);
    }
}
