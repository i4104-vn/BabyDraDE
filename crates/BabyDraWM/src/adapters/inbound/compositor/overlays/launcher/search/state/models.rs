use super::super::index::FileIndex;
use super::super::layout::SearchLayout;
use super::super::SearchItem;
use super::super::SearchText;
use animation::{Easing, Stagger};
use common::constants::launcher::{
    SEARCH_CARET_BLINK_MS, SEARCH_HEADER_HEIGHT, SEARCH_INPUT_HEIGHT, SEARCH_INPUT_SPAN,
    SEARCH_PAD_Y, SEARCH_ROW_HEIGHT, SEARCH_ROW_SPAN, SEARCH_ROW_START, SEARCH_ROW_STEP,
    SEARCH_SECTION_GAP,
};
use std::cell::RefCell;
use std::time::Instant;

pub(crate) struct SearchState {
    pub(super) text: SearchText,
    pub(super) query: String,
    pub(super) items: Vec<SearchItem>,
    pub(super) selected: usize,
    pub(super) reveal: Stagger,
    pub(super) files: FileIndex,
    pub(super) layout: Option<SearchLayout>,
    pub(super) caret_offsets: RefCell<Vec<(f64, usize)>>,
    pub(super) caret_epoch: Instant,
}

impl Default for SearchState {
    fn default() -> Self {
        Self::new()
    }
}

impl SearchState {
    pub(crate) fn new() -> Self {
        Self {
            text: SearchText::new(),
            query: String::new(),
            items: Vec::new(),
            selected: 0,
            reveal: Stagger::new(
                SEARCH_INPUT_SPAN,
                SEARCH_ROW_START,
                SEARCH_ROW_SPAN,
                SEARCH_ROW_STEP,
            ),
            files: FileIndex::new(),
            layout: None,
            caret_offsets: RefCell::new(Vec::new()),
            caret_epoch: Instant::now(),
        }
    }

    pub(crate) fn text_mut(&mut self) -> &mut SearchText {
        &mut self.text
    }

    pub(crate) fn text(&self) -> &str {
        self.text.text()
    }

    pub(crate) fn caret(&self) -> usize {
        self.text.caret()
    }

    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        self.text.selection()
    }

    pub(crate) fn is_active(&self) -> bool {
        !self.text.is_empty() || self.reveal.value() > 0.01
    }

    pub(crate) fn presence(&self) -> f64 {
        Easing::EaseOutCubic.apply(self.reveal.value().clamp(0.0, 1.0))
    }

    pub(crate) fn input_progress(&self) -> f64 {
        self.reveal.progress(0)
    }

    pub(crate) fn row_progress(&self, index: usize) -> f64 {
        self.reveal.progress(index + 1)
    }

    pub(crate) fn animation_tick(&self) -> u64 {
        self.reveal.tween().cache_tick()
    }

    pub(crate) fn caret_visible(&self) -> bool {
        self.caret_phase().is_multiple_of(2)
    }

    pub(crate) fn caret_phase(&self) -> u64 {
        (self.caret_epoch.elapsed().as_millis() / SEARCH_CARET_BLINK_MS as u128) as u64
    }

    pub(crate) fn items(&self) -> &[SearchItem] {
        &self.items
    }

    pub(crate) fn selected(&self) -> usize {
        self.selected
    }

    pub(crate) fn clear(&mut self) {
        self.text.clear();
    }

    pub(crate) fn reset(&mut self) {
        self.text.clear();
        self.query.clear();
        self.items.clear();
        self.selected = 0;
        self.reveal.snap_to(0.0);
        self.layout = None;
        self.caret_offsets.borrow_mut().clear();
    }

    pub(crate) fn content_height(&self) -> f64 {
        let mut height = SEARCH_PAD_Y * 2.0 + SEARCH_INPUT_HEIGHT + SEARCH_SECTION_GAP;
        let mut previous = None;
        for item in &self.items {
            if previous != Some(item.category) {
                height += SEARCH_HEADER_HEIGHT;
                previous = Some(item.category);
            }
            height += SEARCH_ROW_HEIGHT;
        }
        height
    }

    pub(crate) fn set_caret_index(&mut self, index: usize) {
        self.text.set_caret_index(index);
    }
}
