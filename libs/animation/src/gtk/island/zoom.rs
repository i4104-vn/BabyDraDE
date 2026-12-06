use super::handler::{
    child_collapse_opacity, collapse_opacity, interpolate, reveal_opacity, run_tick_animation,
};
use crate::Easing;
use gtk4::prelude::*;
use std::cell::RefCell;

pub fn island_zoom_in(
    widget: &gtk4::Widget,
    target_width: i32,
    target_height: i32,
    duration_ms: u64,
) {
    island_zoom_in_cb(widget, target_width, target_height, duration_ms, || {});
}

pub fn island_zoom_in_cb<F>(
    widget: &gtk4::Widget,
    target_width: i32,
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
        move |w| {
            w.set_opacity(1.0);
            w.set_visible(true);
            w.set_size_request(target_height, target_height);
            if let Some(ref child) = w.first_child() {
                child.set_opacity(0.0);
            }
        },
        move |w, t| {
            let eased_w = Easing::EaseOutCubic.apply(t);
            let current_w = interpolate(target_height, target_width, eased_w);
            w.set_size_request(current_w, target_height);
            if let Some(ref child) = w.first_child() {
                child.set_opacity(reveal_opacity(t));
            }
        },
        move |w| {
            w.set_size_request(target_width, target_height);
            w.set_opacity(1.0);
            if let Some(ref child) = w.first_child() {
                child.set_opacity(1.0);
            }
            if let Some(cb) = on_complete.borrow_mut().take() {
                cb();
            }
        },
    );
}

pub fn island_zoom_out(
    widget: &gtk4::Widget,
    target_width: i32,
    duration_ms: u64,
    hide_after: bool,
) {
    island_zoom_out_cb(widget, target_width, duration_ms, hide_after, || {});
}

pub fn island_zoom_out_cb<F>(
    widget: &gtk4::Widget,
    target_width: i32,
    duration_ms: u64,
    hide_after: bool,
    on_complete: F,
) where
    F: FnOnce() + 'static,
{
    let start_h = widget.height().max(22);
    let on_complete = RefCell::new(Some(on_complete));
    run_tick_animation(
        widget,
        duration_ms,
        |w| {
            if let Some(ref child) = w.first_child() {
                child.set_opacity(1.0);
            }
        },
        move |w, t| {
            w.set_opacity(collapse_opacity(t));
            let eased_w = Easing::EaseOutCubic.apply(t);
            let current_w = interpolate(start_h, target_width, 1.0 - eased_w);
            w.set_size_request(current_w, start_h);
            if let Some(ref child) = w.first_child() {
                child.set_opacity(child_collapse_opacity(t));
            }
        },
        move |w| {
            w.set_size_request(0, 0);
            w.set_opacity(0.0);
            if let Some(ref child) = w.first_child() {
                child.set_opacity(0.0);
            }
            if hide_after {
                w.set_visible(false);
            }
            if let Some(cb) = on_complete.borrow_mut().take() {
                cb();
            }
        },
    );
}
