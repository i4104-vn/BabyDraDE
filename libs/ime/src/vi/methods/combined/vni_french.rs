use bamboo_core::InputMethodPreset;

use crate::{
    model::MethodId,
    vi::preset::{MethodSource, PresetEngine},
};

/// AZERTY key positions mapped to their equivalent VNI digit keys.
const FRENCH_TO_VNI: [(char, char); 10] = [
    ('é', '1'),
    ('"', '2'),
    ('\'', '3'),
    ('(', '4'),
    ('-', '5'),
    ('è', '6'),
    ('_', '7'),
    ('ç', '8'),
    ('à', '9'),
    ('&', '0'),
];

pub(crate) fn engine() -> PresetEngine {
    PresetEngine::new(
        MethodId::VNI_FRENCH,
        MethodSource::Mapped {
            name: "VNI Bàn phím tiếng Pháp",
            preset: InputMethodPreset::Vni,
            map: &FRENCH_TO_VNI,
        },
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
    fn composes_with_french_keyboard_marks() {
        let mut im = engine();
        assert_eq!(press(&mut im, 'a').preedit.as_deref(), Some("a"));
        assert_eq!(press(&mut im, 'è').preedit.as_deref(), Some("â"));
        assert_eq!(press(&mut im, 'é').preedit.as_deref(), Some("ấ"));
        let update = press(&mut im, ' ');
        assert_eq!(update.commit.as_deref(), Some("ấ"));
        assert!(update.forward);
    }
}
