
pub(super) fn byte_at(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map(|(byte, _)| byte)
        .unwrap_or(text.len())
}

pub(super) fn is_word(char: char) -> bool {
    char.is_alphanumeric() || char == '_'
}

pub(super) fn word_start(text: &str, index: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut index = index.min(chars.len());
    while index > 0 && !is_word(chars[index - 1]) {
        index -= 1;
    }
    while index > 0 && is_word(chars[index - 1]) {
        index -= 1;
    }
    index
}

pub(super) fn word_end(text: &str, index: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut index = index.min(chars.len());
    while index < chars.len() && !is_word(chars[index]) {
        index += 1;
    }
    while index < chars.len() && is_word(chars[index]) {
        index += 1;
    }
    index
}
