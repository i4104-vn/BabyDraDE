use crate::{
    engine::InputEngine,
    model::{EngineId, EngineUpdate, KeyEvent, KeyState, MethodId},
    vi::{
        compose,
        rules::{Shape, Tone, Vowel},
    },
};

const BACKSPACE: u32 = 0xff08;
const ESCAPE: u32 = 0xff1b;
const D_STROKE: &str = "đ";

#[derive(Debug, Default)]
pub struct VniEngine {
    buffer: String,
    upper_first: bool,
    committed: String,
}

impl VniEngine {
    pub fn new() -> Self {
        Self::default()
    }

    fn commit(&mut self) -> EngineUpdate {
        compose::emit(&mut self.committed, &self.buffer, self.upper_first)
    }

    fn toggle_shape(vowel: Vowel, shape: Shape) -> Vowel {
        let shaped = vowel.with_shape(shape);
        if shaped == vowel {
            vowel.with_shape(Shape::Plain)
        } else {
            shaped
        }
    }

    fn apply_digit(&mut self, ch: char) -> EngineUpdate {
        if ch == '9' && self.buffer.ends_with('d') {
            let start = self.buffer.len() - 1;
            self.buffer.replace_range(start.., D_STROKE);
            return self.commit();
        }

        let Some((index, len, vowel)) = compose::target_vowel(&self.buffer) else {
            self.buffer.push(ch.to_ascii_lowercase());
            return self.commit();
        };

        let rewritten = match ch {
            '1' => Some(vowel.toggle_tone(Tone::Acute)),
            '2' => Some(vowel.toggle_tone(Tone::Grave)),
            '3' => Some(vowel.toggle_tone(Tone::Hook)),
            '4' => Some(vowel.toggle_tone(Tone::Tilde)),
            '5' => Some(vowel.toggle_tone(Tone::Dot)),
            '6' if matches!(vowel.base(), 'a' | 'e' | 'o') => {
                Some(Self::toggle_shape(vowel, Shape::Circumflex))
            }
            '7' if matches!(vowel.base(), 'o' | 'u') => {
                Some(Self::toggle_shape(vowel, Shape::Horn))
            }
            '8' if vowel.base() == 'a' => Some(Self::toggle_shape(vowel, Shape::Breve)),
            '0' => Some(vowel.clear_tone()),
            _ => None,
        };

        let Some(rewritten) = rewritten else {
            self.buffer.push(ch.to_ascii_lowercase());
            return self.commit();
        };

        compose::replace_vowel(&mut self.buffer, index, len, rewritten);
        self.commit()
    }
}

impl InputEngine for VniEngine {
    fn id(&self) -> EngineId {
        MethodId::VNI.engine_id()
    }

    fn display_name(&self) -> &'static str {
        "VNI"
    }

    fn process(&mut self, event: KeyEvent) -> EngineUpdate {
        if event.state == KeyState::Release {
            return EngineUpdate::forward();
        }

        match event.sym {
            BACKSPACE => {
                return compose::backspace(
                    &mut self.buffer,
                    &mut self.upper_first,
                    &mut self.committed,
                );
            }
            ESCAPE => {
                self.reset();
                return EngineUpdate::forward();
            }
            _ => {}
        }

        let Some(ch) = char::from_u32(event.sym) else {
            return compose::finish(
                &mut self.buffer,
                &mut self.upper_first,
                &mut self.committed,
                EngineUpdate::forward(),
            );
        };

        if ch.is_ascii_digit() {
            return self.apply_digit(ch);
        }

        if compose::is_breaking(event.sym, ch) || !ch.is_ascii_alphabetic() {
            return compose::finish(
                &mut self.buffer,
                &mut self.upper_first,
                &mut self.committed,
                EngineUpdate::forward(),
            );
        }

        let lower = ch.to_ascii_lowercase();
        if lower == 'd' && self.buffer.ends_with('d') {
            let start = self.buffer.len() - 1;
            self.buffer.replace_range(start.., D_STROKE);
            return self.commit();
        }

        if self.buffer.is_empty() && ch.is_ascii_uppercase() {
            self.upper_first = true;
        }
        self.buffer.push(lower);
        self.commit()
    }

    fn reset(&mut self) {
        compose::discard(&mut self.buffer, &mut self.upper_first, &mut self.committed);
    }
}
