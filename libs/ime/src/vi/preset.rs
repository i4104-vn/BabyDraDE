use bamboo_core::{Config, Engine, InputMethodPreset, Mode};

use crate::{
    engine::InputEngine,
    error::ImeError,
    model::{Charset, EngineId, EngineUpdate, KeyEvent, KeyState, MethodId},
};

const BACKSPACE: u32 = 0xff08;
const ESCAPE: u32 = 0xff1b;

const SPECIAL_KEYSYM_START: u32 = 0xff00;

fn config_for(preset: InputMethodPreset) -> Config {
    match preset {
        InputMethodPreset::MicrosoftLayout | InputMethodPreset::Telex2 => {
            Config::builder().auto_correct(false).build()
        }
        _ => Config::default(),
    }
}

#[derive(Debug)]
pub(crate) enum MethodSource {
    Preset(InputMethodPreset),

    Mapped {
        name: &'static str,
        preset: InputMethodPreset,
        map: &'static [(char, char)],
    },
}

#[derive(Debug)]
pub(crate) struct PresetEngine {
    method: MethodId,
    source: MethodSource,
    engine: Engine,
}

impl PresetEngine {
    pub(crate) fn new(method: MethodId, source: MethodSource) -> Self {
        let preset = match &source {
            MethodSource::Preset(preset) | MethodSource::Mapped { preset, .. } => *preset,
        };
        let engine = Engine::from_preset_with_config(preset, config_for(preset));
        Self {
            method,
            source,
            engine,
        }
    }

    fn map_key(&self, ch: char) -> char {
        match &self.source {
            MethodSource::Mapped { map, .. } => map
                .iter()
                .find(|(from, _)| *from == ch)
                .map(|(_, to)| *to)
                .unwrap_or(ch),
            MethodSource::Preset(_) => ch,
        }
    }

    fn commit_and_forward(&mut self) -> EngineUpdate {
        let preedit = self.engine.output_str();
        if preedit.is_empty() {
            return EngineUpdate::forward();
        }
        let commit = preedit.to_owned();
        self.engine.reset();
        EngineUpdate {
            preedit: Some(String::new()),
            commit: Some(commit),
            forward: true,
            ..EngineUpdate::default()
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
            ESCAPE => {
                self.engine.reset();
                return EngineUpdate {
                    preedit: Some(String::new()),
                    forward: true,
                    ..EngineUpdate::default()
                };
            }
            BACKSPACE => {
                if self.engine.output_str().is_empty() {
                    return EngineUpdate::forward();
                }
                self.engine.undo_last_key();
                return EngineUpdate {
                    preedit: Some(self.engine.output_str().to_owned()),
                    ..EngineUpdate::default()
                };
            }
            _ => {}
        }

        if event.sym >= SPECIAL_KEYSYM_START {
            return self.commit_and_forward();
        }
        let Some(ch) = char::from_u32(event.sym) else {
            return self.commit_and_forward();
        };
        if ch.is_whitespace() || ch.is_control() {
            return self.commit_and_forward();
        }

        let key = self.map_key(ch);
        if !self.engine.can_process_key(key) {
            return self.commit_and_forward();
        }

        let previous_preedit = self.engine.output_str().to_owned();
        self.engine.process_key(key, Mode::Vietnamese);
        let preedit = self.engine.output_str().to_owned();
        let commit = self
            .engine
            .just_committed()
            .then_some(previous_preedit)
            .filter(|text| !text.is_empty());

        EngineUpdate {
            preedit: Some(preedit),
            commit,
            ..EngineUpdate::default()
        }
    }

    fn reset(&mut self) {
        self.engine.reset();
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
