use animation::gtk::{play, AnimationGeneration, GenerationToken};
use animation::{slide_in, slide_in_after, Cancel, PlayOptions};
use common::constants::topbar::POPOVER_SLIDE_DISTANCE;
use common::constants::visual::animation::{
    CONTEXT_MENU_ENTER_DURATION_MS, CONTEXT_MENU_ROW_DURATION_MS,
    CONTEXT_MENU_ROW_MAX_STAGGER_INDEX, CONTEXT_MENU_ROW_SLIDE_DISTANCE,
    CONTEXT_MENU_ROW_STAGGER_MS,
};
use common::SlideDirection;
use gtk4::prelude::*;
use gtk4::{Box, Popover, Widget};
use std::time::Duration;

#[derive(Clone)]
struct GenerationCancel {
    generation: AnimationGeneration,
    token: GenerationToken,
}

impl Cancel for GenerationCancel {
    fn is_cancelled(&self) -> bool {
        !self.generation.is_current(self.token)
    }
}

pub(super) fn attach_open_animation(popover: &Popover, content: &Box) {
    let generation = AnimationGeneration::new();
    {
        let generation = generation.clone();
        let content = content.clone();
        popover.connect_map(move |_| play_open(&content, &generation));
    }
    {
        let generation = generation.clone();
        let content = content.clone();
        popover.connect_unmap(move |_| {
            generation.advance();
            content.set_opacity(1.0);
            for row in child_widgets(&content) {
                row.set_opacity(1.0);
            }
        });
    }
}

fn play_open(content: &Box, generation: &AnimationGeneration) {
    let token = generation.advance();
    play_enter(content, generation, token);
    for (index, row) in child_widgets(content).into_iter().enumerate() {
        play_row(&row, index, generation, token);
    }
}

fn play_enter(content: &Box, generation: &AnimationGeneration, token: GenerationToken) {
    content.set_opacity(0.0);
    let cancelled = content.clone();
    play(
        content,
        slide_in(
            SlideDirection::Down,
            POPOVER_SLIDE_DISTANCE,
            Duration::from_millis(CONTEXT_MENU_ENTER_DURATION_MS),
        ),
        PlayOptions::new()
            .cancel(GenerationCancel {
                generation: generation.clone(),
                token,
            })
            .on_cancel(move || cancelled.set_opacity(1.0)),
    );
}

fn play_row(row: &Widget, index: usize, generation: &AnimationGeneration, token: GenerationToken) {
    row.set_opacity(0.0);
    let delay = row_delay(index);
    let cancelled = row.clone();
    play(
        row,
        slide_in_after(
            SlideDirection::Down,
            CONTEXT_MENU_ROW_SLIDE_DISTANCE,
            delay,
            Duration::from_millis(CONTEXT_MENU_ROW_DURATION_MS),
        ),
        PlayOptions::new()
            .cancel(GenerationCancel {
                generation: generation.clone(),
                token,
            })
            .on_cancel(move || cancelled.set_opacity(1.0)),
    );
}

fn row_delay(index: usize) -> Duration {
    Duration::from_millis(
        index.min(CONTEXT_MENU_ROW_MAX_STAGGER_INDEX) as u64 * CONTEXT_MENU_ROW_STAGGER_MS,
    )
}

fn child_widgets(content: &Box) -> Vec<Widget> {
    let mut children = Vec::new();
    let mut child = content.first_child();
    while let Some(widget) = child {
        child = widget.next_sibling();
        children.push(widget);
    }
    children
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_delay_grows_with_the_row_index_until_the_cap() {
        assert_eq!(row_delay(0), Duration::ZERO);
        assert_eq!(
            row_delay(1),
            Duration::from_millis(CONTEXT_MENU_ROW_STAGGER_MS)
        );
        assert_eq!(
            row_delay(100),
            Duration::from_millis(
                CONTEXT_MENU_ROW_MAX_STAGGER_INDEX as u64 * CONTEXT_MENU_ROW_STAGGER_MS
            )
        );
    }

    #[test]
    fn generation_cancel_tracks_the_current_token() {
        let generation = AnimationGeneration::new();
        let token = generation.advance();
        let cancel = GenerationCancel {
            generation: generation.clone(),
            token,
        };

        assert!(!cancel.is_cancelled());
        generation.advance();
        assert!(cancel.is_cancelled());
    }
}
