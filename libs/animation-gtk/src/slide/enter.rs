use animation::Easing;
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

use super::handler::{
    entering_margin, start_margin, AnimationGeneration, GenerationToken, SlideContext,
    SlideDirection, SlideMargins, VisibilityAfter,
};

/// Slides a widget in, aborting when the generation cell no longer matches.
pub fn slide_in_cancelable(
    widget: &gtk4::Widget,
    direction: SlideDirection,
    distance_px: i32,
    duration_ms: u64,
    generation: Rc<Cell<u64>>,
    expected_generation: u64,
) {
    slide_in_generated(
        widget,
        direction,
        distance_px,
        duration_ms,
        &AnimationGeneration::from_cell(generation),
        GenerationToken::new(expected_generation),
    );
}

/// Slides a widget in under an explicit generation token.
pub fn slide_in_generated(
    widget: &gtk4::Widget,
    direction: SlideDirection,
    distance_px: i32,
    duration_ms: u64,
    generation: &AnimationGeneration,
    token: GenerationToken,
) {
    slide_in_inner(
        widget,
        SlideContext {
            direction,
            distance_px,
            duration_ms,
            visibility: VisibilityAfter::Keep,
            cancellation: Some((generation.clone(), token)),
        },
    );
}

/// Slides a widget in from an edge using an eased opacity and margin.
pub fn slide_in(
    widget: &gtk4::Widget,
    direction: SlideDirection,
    distance_px: i32,
    duration_ms: u64,
) {
    slide_in_inner(
        widget,
        SlideContext {
            direction,
            distance_px,
            duration_ms,
            visibility: VisibilityAfter::Keep,
            cancellation: None,
        },
    );
}

fn slide_in_inner(widget: &gtk4::Widget, ctx: SlideContext) {
    let SlideContext {
        direction,
        distance_px,
        duration_ms,
        cancellation,
        ..
    } = ctx;

    widget.set_opacity(0.0);
    widget.set_visible(true);

    let margins = SlideMargins::from_widget(widget);

    match direction {
        SlideDirection::Down => widget.set_margin_top(start_margin(margins.top, distance_px)),
        SlideDirection::Up => widget.set_margin_bottom(start_margin(margins.bottom, distance_px)),
        SlideDirection::Right => widget.set_margin_start(start_margin(margins.start, distance_px)),
        SlideDirection::Left => widget.set_margin_end(start_margin(margins.end, distance_px)),
    }

    let start_time = Cell::new(0i64);
    let dur_us = duration_ms as i64 * 1000;

    widget.add_tick_callback(move |w, clock| {
        if w.root().is_none() {
            return glib::ControlFlow::Break;
        }
        if let Some((ref generation, token)) = cancellation {
            if !generation.is_current(token) {
                w.set_opacity(1.0);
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
            w.set_opacity(1.0);
            restore_margins(w, direction, margins);
            return glib::ControlFlow::Break;
        }

        let t = elapsed_us as f64 / dur_us as f64;
        let eased = Easing::EaseOutCubic.apply(t);

        w.set_opacity(eased.clamp(0.0, 1.0));
        match direction {
            SlideDirection::Down => {
                w.set_margin_top(entering_margin(margins.top, distance_px, eased))
            }
            SlideDirection::Up => {
                w.set_margin_bottom(entering_margin(margins.bottom, distance_px, eased))
            }
            SlideDirection::Right => {
                w.set_margin_start(entering_margin(margins.start, distance_px, eased))
            }
            SlideDirection::Left => {
                w.set_margin_end(entering_margin(margins.end, distance_px, eased))
            }
        }
        glib::ControlFlow::Continue
    });
}

fn restore_margins(widget: &gtk4::Widget, direction: SlideDirection, margins: SlideMargins) {
    match direction {
        SlideDirection::Down => widget.set_margin_top(margins.top),
        SlideDirection::Up => widget.set_margin_bottom(margins.bottom),
        SlideDirection::Right => widget.set_margin_start(margins.start),
        SlideDirection::Left => widget.set_margin_end(margins.end),
    }
}
