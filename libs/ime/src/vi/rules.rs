const A: [&str; 6] = ["a", "á", "à", "ả", "ã", "ạ"];
const A_CIRCUMFLEX: [&str; 6] = ["â", "ấ", "ầ", "ẩ", "ẫ", "ậ"];
const A_BREVE: [&str; 6] = ["ă", "ắ", "ằ", "ẳ", "ẵ", "ặ"];
const E: [&str; 6] = ["e", "é", "è", "ẻ", "ẽ", "ẹ"];
const E_CIRCUMFLEX: [&str; 6] = ["ê", "ế", "ề", "ể", "ễ", "ệ"];
const I: [&str; 6] = ["i", "í", "ì", "ỉ", "ĩ", "ị"];
const O: [&str; 6] = ["o", "ó", "ò", "ỏ", "õ", "ọ"];
const O_CIRCUMFLEX: [&str; 6] = ["ô", "ố", "ồ", "ổ", "ỗ", "ộ"];
const O_HORN: [&str; 6] = ["ơ", "ớ", "ờ", "ở", "ỡ", "ợ"];
const U: [&str; 6] = ["u", "ú", "ù", "ủ", "ũ", "ụ"];
const U_HORN: [&str; 6] = ["ư", "ứ", "ừ", "ử", "ữ", "ự"];
const Y: [&str; 6] = ["y", "ý", "ỳ", "ỷ", "ỹ", "ỵ"];

const BASES: [char; 6] = ['a', 'e', 'i', 'o', 'u', 'y'];
const SHAPES: [Shape; 4] = [Shape::Plain, Shape::Circumflex, Shape::Horn, Shape::Breve];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    None,
    Acute,
    Grave,
    Hook,
    Tilde,
    Dot,
}

impl Tone {
    const fn index(self) -> usize {
        match self {
            Self::None => 0,
            Self::Acute => 1,
            Self::Grave => 2,
            Self::Hook => 3,
            Self::Tilde => 4,
            Self::Dot => 5,
        }
    }

    const fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::None),
            1 => Some(Self::Acute),
            2 => Some(Self::Grave),
            3 => Some(Self::Hook),
            4 => Some(Self::Tilde),
            5 => Some(Self::Dot),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    Plain,
    Circumflex,
    Horn,
    Breve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Vowel {
    base: char,
    shape: Shape,
    tone: Tone,
}

impl Vowel {
    pub(crate) fn from_char(ch: char) -> Option<Self> {
        for base in BASES {
            for shape in SHAPES {
                let Some(table) = form_table(base, shape) else {
                    continue;
                };
                for (index, form) in table.iter().enumerate() {
                    if form.starts_with(ch) {
                        return Some(Self {
                            base,
                            shape,
                            tone: Tone::from_index(index)?,
                        });
                    }
                }
            }
        }
        None
    }

    pub(crate) fn base(self) -> char {
        self.base
    }

    pub(crate) fn shape(self) -> Shape {
        self.shape
    }

    pub(crate) fn to_str(self) -> &'static str {
        form_table(self.base, self.shape).map_or("", |table| table[self.tone.index()])
    }

    pub(crate) fn with_tone(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }

    pub(crate) fn toggle_tone(self, tone: Tone) -> Self {
        let next = if self.tone == tone { Tone::None } else { tone };
        Self { tone: next, ..self }
    }

    pub(crate) fn clear_tone(self) -> Self {
        Self {
            tone: Tone::None,
            ..self
        }
    }

    pub(crate) fn with_shape(self, shape: Shape) -> Self {
        Self { shape, ..self }
    }
}

pub(crate) fn tone_for_key(ch: char) -> Option<Tone> {
    match ch {
        's' => Some(Tone::Acute),
        'f' => Some(Tone::Grave),
        'r' => Some(Tone::Hook),
        'x' => Some(Tone::Tilde),
        'j' => Some(Tone::Dot),
        _ => None,
    }
}

fn form_table(base: char, shape: Shape) -> Option<&'static [&'static str; 6]> {
    match (base, shape) {
        ('a', Shape::Plain) => Some(&A),
        ('a', Shape::Circumflex) => Some(&A_CIRCUMFLEX),
        ('a', Shape::Breve) => Some(&A_BREVE),
        ('e', Shape::Plain) => Some(&E),
        ('e', Shape::Circumflex) => Some(&E_CIRCUMFLEX),
        ('i', Shape::Plain) => Some(&I),
        ('o', Shape::Plain) => Some(&O),
        ('o', Shape::Circumflex) => Some(&O_CIRCUMFLEX),
        ('o', Shape::Horn) => Some(&O_HORN),
        ('u', Shape::Plain) => Some(&U),
        ('u', Shape::Horn) => Some(&U_HORN),
        ('y', Shape::Plain) => Some(&Y),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_entry_round_trips() {
        for base in BASES {
            for shape in SHAPES {
                let Some(table) = form_table(base, shape) else {
                    continue;
                };
                for form in table {
                    let ch = form.chars().next().expect("forms are non-empty");
                    let vowel = Vowel::from_char(ch).expect("table entry is decodable");
                    assert_eq!(vowel.base, base);
                    assert_eq!(vowel.shape, shape);
                    assert_eq!(vowel.to_str(), *form);
                }
            }
        }
    }

    #[test]
    fn tone_can_be_cleared() {
        let vowel = Vowel::from_char('ắ').expect("decodable");
        assert_eq!(vowel.to_str(), "ắ");
        assert_eq!(vowel.clear_tone().to_str(), "ă");
        assert_eq!(vowel.clear_tone().base(), 'a');
    }

    #[test]
    fn shape_can_be_replaced() {
        let vowel = Vowel::from_char('ă').expect("decodable");
        assert_eq!(vowel.with_shape(Shape::Plain).to_str(), "a");
    }
}
