use animation::gtk::{play, AnimationGeneration, GpuLayerBox, PlayOptions};
use animation::{Cancel, GpuFrame};
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

pub(super) fn toggle(
    popover: &gtk4::Popover,
    layer: &GpuLayerBox,
    animating: &Rc<Cell<bool>>,
    generation: &AnimationGeneration,
    duration_ms: u64,
) {
    if animating.get() || popover.parent().is_none() || popover.root().is_none() {
        return;
    }
    if popover.is_visible() {
        popdown_animated(popover, layer, animating, generation, duration_ms, || {});
    } else {
        popover.popup();
    }
}

pub(super) fn popdown_animated<F: FnOnce() + 'static>(
    popover: &gtk4::Popover,
    layer: &GpuLayerBox,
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
    let start_opacity = layer.frame().opacity;
    let finished = layer.clone();
    let cancelled = layer.clone();
    play(
        layer,
        crate::domain::motion::popover_exit(start_opacity, Duration::from_millis(duration_ms)),
        PlayOptions::new()
            .on_complete(move || {
                let mut frame = GpuFrame::default();
                frame.opacity = 0.0;
                finished.set_frame(frame);
                if guard_for_complete.is_cancelled() {
                    return;
                }
                if popover.parent().is_some() && popover.root().is_some() {
                    popover.popdown();
                }
                animating.set(false);
                on_finish();
            })
            .on_cancel(move || cancelled.reset_frame())
            .cancel(guard),
    );
}
