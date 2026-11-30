use bamboo_core::InputMethodPreset;

use crate::{
    model::MethodId,
    vi::preset::{MethodSource, PresetEngine},
};

pub(crate) fn engine() -> PresetEngine {
    PresetEngine::new(
        MethodId::TELEX_VNI_VIQR,
        MethodSource::Preset(InputMethodPreset::TelexVniViqr),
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
    fn accepts_telex_vni_and_viqr_keys() {
        let mut viqr = engine();
        assert_eq!(press(&mut viqr, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut viqr, '^').preedit.as_deref(), Some("â"));

        let mut vni = engine();
        assert_eq!(press(&mut vni, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut vni, '1').preedit.as_deref(), Some("á"));

        let mut telex = engine();
        assert_eq!(press(&mut telex, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut telex, 's').preedit.as_deref(), Some("á"));
    }
}
