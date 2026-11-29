
#[derive(Clone, Debug, Default)]
pub(crate) struct SearchText {
    text: String,
    cursor: usize,
    anchor: Option<usize>,
}

impl SearchText {
    pub(crate) fn new() -> Self {
        Self::default()
    }
    pub(crate) fn text(&self) -> &str {
        &self.text
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub(crate) fn caret(&self) -> usize {
        self.cursor
    }
    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        self.anchor
            .filter(|&anchor| anchor != self.cursor)
            .map(|anchor| (anchor.min(self.cursor), anchor.max(self.cursor)))
    }
    pub(crate) fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.anchor = None;
    }
}

mod edit;

mod words;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::ports::{CaretSelection, CaretUnit};

    #[test]
    fn inserts_at_caret_and_handles_utf8() {
        let mut text = SearchText::new();
        text.insert("héllo");
        text.set_caret_index(1);
        text.insert("ä");
        assert_eq!(text.text(), "häéllo");
        assert_eq!(text.caret(), 2);
    }

    #[test]
    fn selection_is_replaced_by_insertion() {
        let mut text = SearchText::new();
        text.insert("firefox");
        text.home(false);
        for _ in 0..3 {
            text.move_caret(1, CaretUnit::Character, CaretSelection::Extend);
        }
        assert_eq!(text.selection(), Some((0, 3)));
        text.insert("chrome");
        assert_eq!(text.text(), "chromeefox");
        assert_eq!(text.caret(), 6);
        assert_eq!(text.selection(), None);
    }

    #[test]
    fn backspace_delete_and_word_delete() {
        let mut text = SearchText::new();
        text.insert("one two");
        text.backspace();
        assert_eq!(text.text(), "one tw");
        text.delete_word();
        assert_eq!(text.text(), "one ");
        text.delete();
        assert_eq!(text.text(), "one ");
    }

    #[test]
    fn word_movement_and_endpoints() {
        let mut text = SearchText::new();
        text.insert("one two");
        text.end(false);
        text.move_caret(-1, CaretUnit::Word, CaretSelection::Move);
        assert_eq!(text.caret(), 4);
        text.home(true);
        assert_eq!(text.selection(), Some((0, 4)));
        text.select_all();
        assert_eq!(text.selection(), Some((0, 7)));
    }
}
