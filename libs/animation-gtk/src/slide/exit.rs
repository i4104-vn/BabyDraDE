use animation::Easing;
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

use super::handler::{
    exiting_margin, AnimationGeneration, GenerationToken, SlideContext, SlideDirection,
    SlideMargins, VisibilityAfter,
};

/// Slides a widget out, optionally hiding it when the animation completes.
pub fn slide_out(
    widget: &gtk4::Widget,
    direction: SlideDirection,
    distance_px: i32,
    duration_ms: u64,
    visibility: VisibilityAfter,
) {
    slide_out_inner(
        widget,
        SlideContext {
            direction,
            distance_px,
            duration_ms,
            visibility,
            cancellation: None,
        },
        None,
    );
}

fn slide_out_inner(
    widget: &gtk4::Widget,
    ctx: SlideContext,
    on_complete: Option<Box<dyn FnOnce() + 'static>>,
) {
    let SlideContext {
        direction,
        distance_px,
        duration_ms,
        visibility,
        cancellation,
    } = ctx;

    let start_opacity = widget.opacity();
    let margins = SlideMargins::from_widget(widget);

    let start_time = Cell::new(0i64);
    let dur_us = duration_ms as i64 * 1000;
    let on_complete = std::cell::RefCell::new(on_complete);

    widget.add_tick_callback(move |w, clock| {
        if w.root().is_none() {
            return glib::ControlFlow::Break;
        }
        if let Some((ref generation, token)) = cancellation {
            if !generation.is_current(token) {
                w.set_opacity(start_opacity);
                restore_margins(w, direction, margins);
                return glib::ControlFlow::Break;
            }
        }
        let now = clock.frame_time();
        if start_time.get() == 0 {
            start_time.set(now);
        }
        let elapsed_us = now - start_time.get();
        if elapsed_us >= dur_us {
            w.set_opacity(0.0);
            restore_margins(w, direction, margins);
            if visibility.hides() {
                w.set_visible(false);
            }
            if let Some(cb) = on_complete.borrow_mut().take() {
                cb();
            }
            return glib::ControlFlow::Break;
        }

        let t = elapsed_us as f64 / dur_us as f64;
        let eased = Easing::EaseOutCubic.apply(t);

        w.set_opacity((start_opacity * (1.0 - eased)).clamp(0.0, 1.0));
        animate_margins(w, direction, margins, distance_px, eased);
        glib::ControlFlow::Continue
    });
}

/// Slides a widget out and invokes a callback once the animation completes.
pub fn slide_out_cb<F>(
    widget: &gtk4::Widget,
    direction: SlideDirection,
    distance_px: i32,
    duration_ms: u64,
    visibility: VisibilityAfter,
    on_complete: F,
) where
    F: FnOnce() + 'static,
{
    slide_out_inner(
        widget,
        SlideContext {
            direction,
            distance_px,
            duration_ms,
            visibility,
            cancellation: None,
        },
        Some(Box::new(on_complete)),
    );
}

/// Slides a widget out with generation cancellation and a completion callback.
#[allow(clippy::too_many_arguments)]
pub fn slide_out_cb_cancelable<F>(
    widget: &gtk4::Widget,
    direction: SlideDirection,
    distance_px: i32,
    duration_ms: u64,
    hide_after: bool,
    generation: Rc<Cell<u64>>,
    expected_generation: u64,
    on_complete: F,
) where
    F: FnOnce() + 'static,
{
    slide_out_cb_generated(
        widget,
        direction,
        distance_px,
        duration_ms,
        if hide_after {
            VisibilityAfter::Hide
        } else {
            VisibilityAfter::Keep
        },
        &AnimationGeneration::from_cell(generation),
        GenerationToken::new(expected_generation),
        on_complete,
    );
}

/// Slides a widget out under an explicit generation token and reports completion.
pub fn slide_out_cb_generated<F>(
    widget: &gtk4::Widget,
    direction: SlideDirection,
    distance_px: i32,
    duration_ms: u64,
    visibility: VisibilityAfter,
    generation: &AnimationGeneration,
    token: GenerationToken,
    on_complete: F,
) where
    F: FnOnce() + 'static,
{
    slide_out_inner(
        widget,
        SlideContext {
            direction,
            distance_px,
            duration_ms,
            visibility,
            cancellation: Some((generation.clone(), token)),
        },
        Some(Box::new(on_complete)),
    );
}

fn restore_margins(widget: &gtk4::Widget, direction: SlideDirection, margins: SlideMargins) {
    match direction {
        SlideDirection::Down => widget.set_margin_bottom(margins.bottom),
        SlideDirection::Up => widget.set_margin_top(margins.top),
        SlideDirection::Right => widget.set_margin_end(margins.end),
        SlideDirection::Left => widget.set_margin_start(margins.start),
    }
}

fn animate_margins(
    widget: &gtk4::Widget,
    direction: SlideDirection,
    margins: SlideMargins,
    distance: i32,
    eased: f64,
) {
    match direction {
        SlideDirection::Down => {
            widget.set_margin_bottom(exiting_margin(margins.bottom, distance, eased))
        }
        SlideDirection::Up => widget.set_margin_top(exiting_margin(margins.top, distance, eased)),
        SlideDirection::Right => {
            widget.set_margin_end(exiting_margin(margins.end, distance, eased))
        }
        SlideDirection::Left => {
            widget.set_margin_start(exiting_margin(margins.start, distance, eased))
        }
    }
}
