use crate::{model::EngineUpdate, vi::rules::Vowel};

pub(crate) fn vowels(buffer: &str) -> Vec<(usize, usize, Vowel)> {
    buffer
        .char_indices()
        .filter_map(|(index, ch)| Vowel::from_char(ch).map(|vowel| (index, ch.len_utf8(), vowel)))
        .collect()
}

pub(crate) fn target_vowel(buffer: &str) -> Option<(usize, usize, Vowel)> {
    let vowels = vowels(buffer);
    match vowels.len() {
        0 => None,
        1 => vowels.into_iter().next(),
        _ => {
            let last = vowels[vowels.len() - 1].2.base();
            let (prev_index, _, prev_vowel) = vowels[vowels.len() - 2];
            let prev = prev_vowel.base();
            let prefix = &buffer[..prev_index];
            let backoff_from_a = last == 'a'
                && matches!(prev, 'i' | 'u')
                && !prefix.ends_with('g')
                && !prefix.ends_with('q');
            let backoff = matches!(last, 'i' | 'y' | 'u') || backoff_from_a;
            let index = if backoff {
                vowels.len() - 2
            } else {
                vowels.len() - 1
            };
            vowels.into_iter().nth(index)
        }
    }
}

pub(crate) fn last_vowel(buffer: &str) -> Option<(usize, usize, Vowel)> {
    vowels(buffer).into_iter().next_back()
}

pub(crate) fn replace_vowel(buffer: &mut String, index: usize, len: usize, vowel: Vowel) {
    buffer.replace_range(index..index + len, vowel.to_str());
}

pub(crate) fn rendered(buffer: &str, upper_first: bool) -> String {
    let mut text = buffer.to_string();
    let first = if upper_first {
        text.chars().next()
    } else {
        None
    };
    if let Some(ch) = first {
        let upper: String = ch.to_uppercase().collect();
        text.replace_range(0..ch.len_utf8(), &upper);
    }
    text
}

pub(crate) fn emit(committed: &mut String, buffer: &str, upper_first: bool) -> EngineUpdate {
    let text = rendered(buffer, upper_first);
    let delete_before = committed.len() as u32;
    *committed = text.clone();
    EngineUpdate {
        commit: Some(text),
        delete_before,
        forward: false,
    }
}

pub(crate) fn discard(buffer: &mut String, upper_first: &mut bool, committed: &mut String) {
    buffer.clear();
    committed.clear();
    *upper_first = false;
}

pub(crate) fn finish(
    buffer: &mut String,
    upper_first: &mut bool,
    committed: &mut String,
    update: EngineUpdate,
) -> EngineUpdate {
    discard(buffer, upper_first, committed);
    update
}

pub(crate) fn backspace(
    buffer: &mut String,
    upper_first: &mut bool,
    committed: &mut String,
) -> EngineUpdate {
    let Some((_, ch)) = buffer.char_indices().next_back() else {
        return EngineUpdate::forward();
    };
    buffer.truncate(buffer.len() - ch.len_utf8());
    *committed = rendered(buffer, *upper_first);
    if buffer.is_empty() {
        *upper_first = false;
    }
    EngineUpdate::forward()
}

pub(crate) fn is_breaking(sym: u32, ch: char) -> bool {
    (0xff00..0xffff).contains(&sym) || !ch.is_ascii_alphabetic()
}
