use crate::{
    engine::InputEngine,
    model::{EngineId, EngineUpdate, KeyEvent, KeyState, MethodId},
    vi::{
        compose::{
            backspace, discard, finish, is_breaking, last_vowel, rendered, replace_vowel,
            target_vowel, vowels,
        },
        rules::{tone_for_key, Shape, Vowel},
    },
};

const BACKSPACE: u32 = 0xff08;
const ESCAPE: u32 = 0xff1b;
const D_STROKE: &str = "đ";

#[derive(Debug, Default)]
pub struct TelexEngine {
    buffer: String,
    upper_first: bool,
}

impl TelexEngine {
    pub fn new() -> Self {
        Self::default()
    }

    fn update(&self) -> EngineUpdate {
        EngineUpdate {
            preedit: Some(rendered(&self.buffer, self.upper_first)),
            ..EngineUpdate::default()
        }
    }

    fn shape_with_w(&mut self, index: usize, len: usize, vowel: Vowel) {
        let shaped = match (vowel.base(), vowel.shape()) {
            ('a', Shape::Plain | Shape::Breve | Shape::Circumflex) => {
                let next = if vowel.shape() == Shape::Breve {
                    Shape::Plain
                } else {
                    Shape::Breve
                };
                vowel.with_shape(next)
            }
            ('e', Shape::Plain) => vowel.with_shape(Shape::Circumflex),
            ('e', Shape::Circumflex) => vowel.with_shape(Shape::Plain),
            ('o', Shape::Plain | Shape::Circumflex) => vowel.with_shape(Shape::Horn),
            ('o', Shape::Horn) => vowel.with_shape(Shape::Plain),
            ('u', Shape::Plain) => vowel.with_shape(Shape::Horn),
            ('u', Shape::Horn) => vowel.with_shape(Shape::Plain),
            _ => return,
        };

        replace_vowel(&mut self.buffer, index, len, shaped);
        if shaped.base() == 'o' && shaped.shape() == Shape::Horn {
            if let Some((prev_index, prev_len, prev)) = vowels(&self.buffer)
                .into_iter()
                .rfind(|(at, _, _)| *at < index)
            {
                if prev.base() == 'u' && prev.shape() == Shape::Plain {
                    replace_vowel(
                        &mut self.buffer,
                        prev_index,
                        prev_len,
                        prev.with_shape(Shape::Horn),
                    );
                }
            }
        }
    }
}

impl InputEngine for TelexEngine {
    fn id(&self) -> EngineId {
        MethodId::TELEX.engine_id()
    }

    fn display_name(&self) -> &'static str {
        "Telex"
    }

    fn process(&mut self, event: KeyEvent) -> EngineUpdate {
        if event.state == KeyState::Release {
            return EngineUpdate::forward();
        }

        match event.sym {
            BACKSPACE => {
                return backspace(&mut self.buffer, &mut self.upper_first);
            }
            ESCAPE => {
                self.reset();
                return EngineUpdate {
                    preedit: Some(String::new()),
                    forward: true,
                    ..EngineUpdate::default()
                };
            }
            _ => {}
        }

        let Some(ch) = char::from_u32(event.sym) else {
            return finish(
                &mut self.buffer,
                &mut self.upper_first,
                EngineUpdate::forward(),
            );
        };

        if is_breaking(event.sym, ch) {
            return finish(
                &mut self.buffer,
                &mut self.upper_first,
                EngineUpdate::forward(),
            );
        }

        let lower = ch.to_ascii_lowercase();
        if self.buffer.is_empty() && ch.is_ascii_uppercase() {
            self.upper_first = true;
        }

        if let Some(tone) = tone_for_key(lower) {
            if let Some((index, len, vowel)) = target_vowel(&self.buffer) {
                let repeated = vowel.with_tone(tone) == vowel;
                let updated = if repeated {
                    vowel.clear_tone()
                } else {
                    vowel.with_tone(tone)
                };
                replace_vowel(&mut self.buffer, index, len, updated);
                if repeated {
                    self.buffer.push(lower);
                }
                return self.update();
            }
        }

        if lower == 'z' {
            if let Some((index, len, vowel)) = target_vowel(&self.buffer) {
                replace_vowel(&mut self.buffer, index, len, vowel.clear_tone());
                return self.update();
            }
        }

        if lower == 'w' {
            if let Some((index, len, vowel)) = last_vowel(&self.buffer) {
                self.shape_with_w(index, len, vowel);
                return self.update();
            }
            self.buffer.push('ư');
            return self.update();
        }

        if let Some((index, len, vowel)) = last_vowel(&self.buffer) {
            let doubled = vowel.base() == lower
                && matches!(vowel.base(), 'a' | 'e' | 'o')
                && vowel.shape() == Shape::Plain;
            if doubled {
                replace_vowel(
                    &mut self.buffer,
                    index,
                    len,
                    vowel.with_shape(Shape::Circumflex),
                );
                return self.update();
            }
        }

        if lower == 'd' && self.buffer.ends_with('d') {
            let start = self.buffer.len() - 1;
            self.buffer.replace_range(start.., D_STROKE);
            return self.update();
        }

        self.buffer.push(lower);
        self.update()
    }

    fn reset(&mut self) {
        discard(&mut self.buffer, &mut self.upper_first);
    }
}

#[cfg(test)]
mod tests {
    use super::TelexEngine;
    use crate::{engine::InputEngine, model::KeyEvent};

    fn press(engine: &mut TelexEngine, key: char) -> crate::EngineUpdate {
        engine.process(KeyEvent::pressed(key.into()))
    }

    #[test]
    fn composes_a_tone_from_the_committed_syllable() {
        let mut engine = TelexEngine::new();
        let mut text = String::new();

        for (key, expected_preedit) in [('h', "h"), ('o', "ho"), ('a', "hoa"), ('f', "hoà")] {
            let update = press(&mut engine, key);
            assert_eq!(update.preedit.as_deref(), Some(expected_preedit));
            assert!(update.commit.is_none());
            assert!(!update.forward);
        }
        let update = press(&mut engine, ' ');
        text.push_str(update.commit.as_deref().expect("syllable is committed"));
        assert!(update.forward);

        assert_eq!(text, "hoà");
    }

    #[test]
    fn modifier_and_non_text_keysyms_are_forwarded() {
        let mut engine = TelexEngine::new();

        assert!(engine.process(KeyEvent::pressed(0xffe9)).forward);
        assert!(engine.process(KeyEvent::pressed(0xff09)).forward);
    }
}
