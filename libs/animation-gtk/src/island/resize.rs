use animation::Easing;
use gtk4::prelude::*;
use std::cell::RefCell;

use super::handler::{interpolate, run_tick_animation};

/// Animates a widget's width to the target and invokes a callback when it settles.
pub fn island_animate_width<F>(
    widget: &gtk4::Widget,
    start_width: i32,
    target_width: i32,
    duration_ms: u64,
    on_complete: F,
) where
    F: FnOnce() + 'static,
{
    let on_complete = RefCell::new(Some(on_complete));
    run_tick_animation(
        widget,
        duration_ms,
        |_| {},
        move |w, t| {
            let eased = Easing::EaseOutCubic.apply(t);
            w.set_size_request(interpolate(start_width, target_width, eased), -1);
        },
        move |w| {
            w.set_size_request(target_width, -1);
            if let Some(cb) = on_complete.borrow_mut().take() {
                cb();
            }
        },
    );
}

/// Animates a widget's width and height together, fading out when either target is zero.
pub fn island_animate_size<F>(
    widget: &gtk4::Widget,
    start_width: i32,
    target_width: i32,
    start_height: i32,
    target_height: i32,
    duration_ms: u64,
    on_complete: F,
) where
    F: FnOnce() + 'static,
{
    let on_complete = RefCell::new(Some(on_complete));
    run_tick_animation(
        widget,
        duration_ms,
        |w| {
            w.set_opacity(1.0);
            w.set_visible(true);
            if let Some(ref child) = w.first_child() {
                child.set_opacity(1.0);
            }
        },
        move |w, t| {
            let eased = Easing::EaseOutBackSoft.apply(t);
            let current_w = interpolate(start_width, target_width, eased);
            let current_h = interpolate(start_height, target_height, eased);
            w.set_size_request(current_w.max(0), current_h.max(0));

            if target_width == 0 || target_height == 0 {
                w.set_opacity((1.0 - eased).clamp(0.0, 1.0));
            } else {
                w.set_opacity(1.0);
            }
        },
        move |w| {
            w.set_size_request(target_width, target_height);
            let target_op = if target_width == 0 || target_height == 0 {
                0.0
            } else {
                1.0
            };
            w.set_opacity(target_op);
            if let Some(ref child) = w.first_child() {
                child.set_opacity(target_op);
            }
            if let Some(cb) = on_complete.borrow_mut().take() {
                cb();
            }
        },
    );
}
