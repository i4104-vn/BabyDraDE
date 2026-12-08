use animation::Easing;
use common::constants::lock::{
    LOCK_BLUR_DIVISORS, LOCK_BLUR_FADE_DURATION, LOCK_BLUR_FIRST_DELAY, LOCK_BLUR_STEP_DELAY,
    LOCK_REVERSE_FADE_DURATION,
};
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone)]
pub(super) struct LockTransition {
    pub(super) stack: gtk4::Stack,
    pub(super) cancelled: Rc<Cell<bool>>,
    pub(super) last_blur_frame: Rc<Cell<usize>>,
}

pub(super) fn fade_in_lock(window: &gtk4::ApplicationWindow) {
    fade_opacity(
        window.upcast_ref(),
        window.opacity(),
        1.0,
        LOCK_BLUR_FADE_DURATION,
        None,
        None,
    );
}

pub(super) fn reverse_lock_transition(
    stacks: Vec<LockTransition>,
    windows: Vec<gtk4::ApplicationWindow>,
    on_complete: Rc<dyn Fn()>,
) {
    for transition in &stacks {
        transition.cancelled.set(true);
    }

    if windows.is_empty() {
        on_complete();
        return;
    }

    let remaining = Rc::new(Cell::new(windows.len()));
    for window in windows {
        let remaining = remaining.clone();
        let on_complete = on_complete.clone();
        let done = Rc::new(move || {
            let left = remaining.get().saturating_sub(1);
            remaining.set(left);
            if left == 0 {
                on_complete();
            }
        });
        let from = window.opacity();
        fade_opacity(
            window.upcast_ref(),
            from,
            0.0,
            LOCK_REVERSE_FADE_DURATION,
            None,
            Some(done),
        );
    }
}

fn fade_opacity(
    widget: &gtk4::Widget,
    from: f64,
    to: f64,
    duration: Duration,
    cancelled: Option<&Rc<Cell<bool>>>,
    on_complete: Option<Rc<dyn Fn()>>,
) {
    let widget = widget.clone();
    let cancelled = cancelled.cloned();
    let on_complete = RefCell::new(on_complete);
    let started_at = Cell::new(0i64);
    let duration_us = duration.as_micros().max(1) as i64;

    widget.add_tick_callback(move |widget, clock| {
        if cancelled.as_ref().map_or(false, |flag| flag.get()) {
            return glib::ControlFlow::Break;
        }

        let now = clock.frame_time();
        if started_at.get() == 0 {
            started_at.set(now);
        }
        let progress = ((now - started_at.get()) as f64 / duration_us as f64).clamp(0.0, 1.0);
        widget.set_opacity(from + (to - from) * Easing::EaseInOutCubic.apply(progress));

        if progress >= 1.0 {
            widget.set_opacity(to);
            if let Some(callback) = on_complete.borrow_mut().take() {
                callback();
            }
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
}

pub(super) fn schedule_blur_transition(transition: LockTransition, image_path: PathBuf) {
    let source = match gtk4::gdk_pixbuf::Pixbuf::from_file(&image_path) {
        Ok(pixbuf) => pixbuf,
        Err(_) => return,
    };
    schedule_blur_step(transition, source, 0);
}

fn schedule_blur_step(transition: LockTransition, source: gtk4::gdk_pixbuf::Pixbuf, step: usize) {
    let delay = if step == 0 {
        LOCK_BLUR_FIRST_DELAY
    } else {
        LOCK_BLUR_STEP_DELAY
    };

    glib::timeout_add_local_once(delay, move || {
        if transition.cancelled.get() {
            return;
        }

        let divisor = LOCK_BLUR_DIVISORS[step];
        if let Some(frame) = blur_transition_frame(&source, divisor) {
            let texture = gtk4::gdk::Texture::for_pixbuf(&frame);
            let picture = gtk4::Picture::new();
            picture.set_paintable(Some(&texture));
            picture.set_can_shrink(true);
            picture.set_content_fit(gtk4::ContentFit::Cover);
            picture.set_hexpand(true);
            picture.set_vexpand(true);
            transition
                .stack
                .add_named(&picture, Some(&format!("blur-{}", step + 1)));
            transition
                .stack
                .set_visible_child_name(&format!("blur-{}", step + 1));
            transition.last_blur_frame.set(step + 1);
        }

        if step + 1 < LOCK_BLUR_DIVISORS.len() {
            schedule_blur_step(transition, source, step + 1);
        } else {
            glib::timeout_add_local_once(LOCK_BLUR_STEP_DELAY, move || {
                fade_out_transition(transition);
            });
        }
    });
}

fn blur_transition_frame(
    source: &gtk4::gdk_pixbuf::Pixbuf,
    divisor: i32,
) -> Option<gtk4::gdk_pixbuf::Pixbuf> {
    let width = source.width();
    let height = source.height();
    let reduced = source.scale_simple(
        (width / divisor).max(1),
        (height / divisor).max(1),
        gtk4::gdk_pixbuf::InterpType::Bilinear,
    )?;
    reduced.scale_simple(width, height, gtk4::gdk_pixbuf::InterpType::Bilinear)
}

fn fade_out_transition(transition: LockTransition) {
    let cancelled = transition.cancelled.clone();
    let stack = transition.stack.clone();
    let stack_on_complete = stack.clone();
    fade_opacity(
        stack.upcast_ref(),
        1.0,
        0.0,
        LOCK_BLUR_FADE_DURATION,
        Some(&cancelled),
        Some(Rc::new(move || stack_on_complete.set_visible(false))),
    );
}
