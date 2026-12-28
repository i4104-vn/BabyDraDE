use super::words::{byte_at, word_end, word_start};
use super::SearchText;
use crate::adapters::inbound::compositor::ports::{CaretSelection, CaretUnit};

impl SearchText {
    pub(crate) fn insert(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if let Some((start, end)) = self.selection() {
            self.remove_range(start, end);
        }
        let at = byte_at(&self.text, self.cursor);
        self.text.insert_str(at, text);
        self.cursor += text.chars().count();
        self.anchor = None;
    }

    pub(crate) fn backspace(&mut self) {
        if let Some((start, end)) = self.selection() {
            self.remove_range(start, end);
        } else if self.cursor > 0 {
            self.remove_range(self.cursor - 1, self.cursor);
        }
    }

    pub(crate) fn delete(&mut self) {
        if let Some((start, end)) = self.selection() {
            self.remove_range(start, end);
        } else if self.cursor < self.text.chars().count() {
            self.remove_range(self.cursor, self.cursor + 1);
        }
    }

    pub(crate) fn delete_word(&mut self) {
        if let Some((start, end)) = self.selection() {
            self.remove_range(start, end);
            return;
        }
        let start = word_start(&self.text, self.cursor);
        if start < self.cursor {
            self.remove_range(start, self.cursor);
        }
    }

    pub(crate) fn move_caret(
        &mut self,
        direction: i32,
        unit: CaretUnit,
        selection: CaretSelection,
    ) {
        let word = unit == CaretUnit::Word;
        let extend = selection == CaretSelection::Extend;
        let current = self.cursor;
        let target = if direction < 0 {
            if word {
                word_start(&self.text, current)
            } else {
                current.saturating_sub(1)
            }
        } else if word {
            word_end(&self.text, current)
        } else {
            (current + 1).min(self.text.chars().count())
        };
        self.set_caret(target, extend);
    }

    pub(crate) fn home(&mut self, selection: CaretSelection) {
        self.set_caret(0, selection == CaretSelection::Extend);
    }

    pub(crate) fn end(&mut self, selection: CaretSelection) {
        let end = self.text.chars().count();
        self.set_caret(end, selection == CaretSelection::Extend);
    }

    pub(crate) fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.text.chars().count();
    }

    pub(crate) fn set_caret_index(&mut self, index: usize) {
        self.anchor = None;
        self.cursor = index.min(self.text.chars().count());
    }

    fn set_caret(&mut self, target: usize, extend: bool) {
        if extend {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        self.cursor = target;
        if self.anchor == Some(target) {
            self.anchor = None;
        }
    }

    fn remove_range(&mut self, start: usize, end: usize) {
        let from = byte_at(&self.text, start);
        let to = byte_at(&self.text, end);
        self.text.replace_range(from..to, "");
        self.cursor = start;
        self.anchor = None;
    }
}
