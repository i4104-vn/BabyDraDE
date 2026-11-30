use bamboo_core::{Config, Engine, InputMethod, InputMethodPreset, Mode};

use crate::{
    engine::InputEngine,
    error::ImeError,
    model::{Charset, EngineId, EngineUpdate, KeyEvent, KeyState, MethodId},
};

const BACKSPACE: u32 = 0xff08;
const ESCAPE: u32 = 0xff1b;
/// X11 function/modifier keys live in this range and are never text input.
const SPECIAL_KEYSYM_START: u32 = 0xff00;
/// Keeps a stuck composition from growing without bound when no break key arrives.
const MAX_RAW_LEN: usize = 64;

/// Source of the transformation rules used by a [`PresetEngine`].
#[derive(Debug)]
pub(crate) enum MethodSource {
    Preset(InputMethodPreset),
    /// AZERTY/French keys are mapped to equivalent VNI digits before composing.
    Mapped {
        name: &'static str,
        preset: InputMethodPreset,
        map: &'static [(char, char)],
    },
}

/// Input engine backed by a Bamboo input-method definition.
#[derive(Debug)]
pub(crate) struct PresetEngine {
    method: MethodId,
    source: MethodSource,
    raw: String,
}

impl PresetEngine {
    pub(crate) fn new(method: MethodId, source: MethodSource) -> Self {
        Self {
            method,
            source,
            raw: String::new(),
        }
    }

    fn input_method(&self) -> InputMethod {
        match &self.source {
            MethodSource::Preset(preset) | MethodSource::Mapped { preset, .. } => {
                InputMethod::from_preset(*preset)
            }
        }
    }

    fn render(&self) -> String {
        if self.raw.is_empty() {
            return String::new();
        }
        let config = Config {
            auto_correct: false,
            ..Config::default()
        };
        Engine::with_config(self.input_method(), config)
            .process_str(&self.raw, Mode::Vietnamese)
            .output()
            .into_owned()
    }

    fn update(&self) -> EngineUpdate {
        EngineUpdate {
            preedit: Some(self.render()),
            ..EngineUpdate::default()
        }
    }

    fn finish(&mut self, update: EngineUpdate) -> EngineUpdate {
        let commit = {
            let rendered = self.render();
            (!rendered.is_empty()).then_some(rendered)
        };
        self.raw.clear();
        EngineUpdate {
            preedit: Some(String::new()),
            commit,
            ..update
        }
    }
}

impl InputEngine for PresetEngine {
    fn id(&self) -> EngineId {
        self.method.engine_id()
    }

    fn display_name(&self) -> &'static str {
        match &self.source {
            MethodSource::Preset(preset) => preset.name(),
            MethodSource::Mapped { name, .. } => name,
        }
    }

    fn process(&mut self, event: KeyEvent) -> EngineUpdate {
        if event.state == KeyState::Release {
            return EngineUpdate::forward();
        }

        match event.sym {
            BACKSPACE => {
                if self.raw.is_empty() {
                    return EngineUpdate::forward();
                }
                self.raw.pop();
                return self.update();
            }
            ESCAPE => {
                self.raw.clear();
                return EngineUpdate {
                    preedit: Some(String::new()),
                    forward: true,
                    ..EngineUpdate::default()
                };
            }
            _ => {}
        }

        if event.sym >= SPECIAL_KEYSYM_START {
            return self.finish(EngineUpdate::forward());
        }
        let Some(ch) = char::from_u32(event.sym) else {
            return self.finish(EngineUpdate::forward());
        };
        if ch.is_whitespace() || ch.is_control() {
            return self.finish(EngineUpdate::forward());
        }
        if self.raw.len() >= MAX_RAW_LEN {
            let committed = self.finish(EngineUpdate::default());
            self.raw.push(ch);
            return EngineUpdate {
                commit: committed.commit,
                ..self.update()
            };
        }
        let key = match &self.source {
            MethodSource::Mapped { map, .. } => map
                .iter()
                .find(|(from, _)| *from == ch)
                .map(|(_, to)| *to)
                .unwrap_or(ch),
            _ => ch,
        };
        self.raw.push(key);
        self.update()
    }

    fn reset(&mut self) {
        self.raw.clear();
    }

    fn select_charset(&mut self, _charset: Charset) -> Result<(), ImeError> {
        Ok(())
    }

    fn active_charset(&self) -> Option<Charset> {
        Some(Charset::Unicode)
    }
}

#[cfg(test)]
mod tests {
    use super::{MethodSource, PresetEngine};
    use crate::{engine::InputEngine, model::KeyEvent};
    use bamboo_core::InputMethodPreset;

    fn press(engine: &mut PresetEngine, key: char) -> crate::EngineUpdate {
        engine.process(KeyEvent::pressed(key.into()))
    }

    #[test]
    fn composes_and_commits_a_syllable() {
        let mut engine = PresetEngine::new(
            crate::MethodId::TELEX,
            MethodSource::Preset(InputMethodPreset::Telex),
        );
        for (key, expected) in [('h', "h"), ('o', "ho"), ('a', "hoa"), ('f', "hòa")] {
            assert_eq!(press(&mut engine, key).preedit.as_deref(), Some(expected));
        }
        let update = press(&mut engine, ' ');
        assert_eq!(update.commit.as_deref(), Some("hòa"));
        assert!(update.forward);
    }

    #[test]
    fn backspace_edits_preedit_then_forwards_after_commit() {
        let mut engine = PresetEngine::new(
            crate::MethodId::TELEX,
            MethodSource::Preset(InputMethodPreset::Telex),
        );
        for key in ['h', 'o'] {
            press(&mut engine, key);
        }
        let update = engine.process(KeyEvent::pressed(0xff08));
        assert_eq!(update.preedit.as_deref(), Some("h"));
        assert!(!update.forward);

        assert_eq!(press(&mut engine, ' ').commit.as_deref(), Some("h"));
        let update = engine.process(KeyEvent::pressed(0xff08));
        assert!(update.forward);
        assert!(update.preedit.is_none());
        assert!(update.commit.is_none());
    }
}
