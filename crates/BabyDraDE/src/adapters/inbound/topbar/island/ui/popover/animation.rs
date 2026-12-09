use animation::gtk::{play, AnimationGeneration, PlayOptions};
use animation::Cancel;
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

pub(super) fn toggle(
    popover: &gtk4::Popover,
    content: &gtk4::Box,
    animating: &Rc<Cell<bool>>,
    generation: &AnimationGeneration,
    duration_ms: u64,
) {
    if animating.get() || popover.parent().is_none() || popover.root().is_none() {
        return;
    }
    if popover.is_visible() {
        popdown_animated(popover, content, animating, generation, duration_ms, || {});
    } else {
        popover.popup();
    }
}

fn popdown_animated<F: FnOnce() + 'static>(
    popover: &gtk4::Popover,
    content: &gtk4::Box,
    animating: &Rc<Cell<bool>>,
    generation: &AnimationGeneration,
    duration_ms: u64,
    on_finish: F,
) {
    if animating.get() {
        generation.advance();
        animating.set(false);
    }
    if popover.parent().is_none() || popover.root().is_none() || !popover.is_visible() {
        if popover.parent().is_some() && popover.root().is_some() {
            popover.popdown();
        }
        on_finish();
        return;
    }
    animating.set(true);
    let guard = generation.begin();
    let guard_for_complete = guard.clone();

    let popover = popover.clone();
    let animating = animating.clone();
    let start_opacity = content.opacity();
    let finished = content.clone();
    let cancelled = content.clone();
    play(
        content,
        crate::domain::motion::popover_exit(start_opacity, Duration::from_millis(duration_ms)),
        PlayOptions::new()
            .on_complete(move || {
                finished.set_opacity(0.0);
                if guard_for_complete.is_cancelled() {
                    return;
                }
                if popover.parent().is_some() && popover.root().is_some() {
                    popover.popdown();
                }
                animating.set(false);
                on_finish();
            })
            .on_cancel(move || cancelled.set_opacity(start_opacity))
            .cancel(guard),
    );
}
