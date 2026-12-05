<<<<<<< HEAD:libs/animation-gtk/src/width.rs
use animation::Easing;
=======
use crate::Easing;
>>>>>>> refs/remotes/origin/main:libs/animation/src/gtk/width.rs

use gtk4::prelude::*;

use std::cell::{Cell, RefCell};

use std::rc::Rc;

<<<<<<< HEAD:libs/animation-gtk/src/width.rs
const WIDTH_GEN_KEY: &str = "BabyDraDE.animation-gtk.width-anim-gen";
=======
const WIDTH_GEN_KEY: &str = "BabyDraDE.animation.gtk.width-anim-gen";
>>>>>>> refs/remotes/origin/main:libs/animation/src/gtk/width.rs

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fade {
    In,
    Out,
}

fn fade_for(from: i32, to: i32) -> Option<Fade> {
    if to == 0 {
        Some(Fade::Out)
    } else if from == 0 {
        Some(Fade::In)
    } else {
        None
    }
}

fn interpolate(start: i32, target: i32, eased: f64) -> i32 {
    start + ((target - start) as f64 * eased) as i32
}

fn eased_width(from: i32, to: i32, eased: f64) -> i32 {
    interpolate(from, to, eased).max(0)
}

fn opacity_at(fade: Fade, eased: f64) -> f64 {
    match fade {
        Fade::In => eased.clamp(0.0, 1.0),
        Fade::Out => (1.0 - eased).clamp(0.0, 1.0),
    }
}

fn start_opacity(fade: Fade) -> f64 {
    match fade {
        Fade::In => 0.0,
        Fade::Out => 1.0,
    }
}

fn end_opacity(fade: Fade) -> f64 {
    match fade {
        Fade::In => 1.0,
        Fade::Out => 0.0,
    }
}

fn width_generation(widget: &gtk4::Widget) -> Rc<Cell<u64>> {
    if let Some(slot) = unsafe { widget.data::<Rc<Cell<u64>>>(WIDTH_GEN_KEY) } {
        return unsafe { slot.as_ref() }.clone();
    }
    let slot = Rc::new(Cell::new(0));
    unsafe { widget.set_data(WIDTH_GEN_KEY, slot.clone()) };
    slot
}

fn run_width_tick(
    widget: &gtk4::Widget,
    duration_ms: u64,
    setup: impl FnOnce(&gtk4::Widget) + 'static,
    frame: impl Fn(&gtk4::Widget, f64) + 'static,
    finish: impl FnOnce(&gtk4::Widget) + 'static,
) {
    let generation = width_generation(widget);
    let token = generation.get().wrapping_add(1);
    generation.set(token);
    setup(widget);
    let finish = RefCell::new(Some(finish));
    let start_time = Cell::new(0i64);
    let dur_us = duration_ms.saturating_mul(1000).min(i64::MAX as u64) as i64;
    widget.add_tick_callback(move |w, clock| {
        if generation.get() != token {
            return glib::ControlFlow::Break;
        }
        let now = clock.frame_time();
        if start_time.get() == 0 {
            start_time.set(now);
        }
        let elapsed_us = now - start_time.get();
        if elapsed_us >= dur_us {
            if let Some(step) = finish.borrow_mut().take() {
                step(w);
            }
            return glib::ControlFlow::Break;
        }
        frame(w, elapsed_us as f64 / dur_us as f64);
        glib::ControlFlow::Continue
    });
}

pub fn animate_width(
    widget: &gtk4::Widget,
    from: i32,
    to: i32,
    duration_ms: u64,
    on_complete: impl FnOnce() + 'static,
) {
    let on_complete = RefCell::new(Some(on_complete));
    run_width_tick(
        widget,
        duration_ms,
        |_| {},
        move |w, t| {
            let eased = Easing::EaseOutCubic.apply(t);
            w.set_size_request(eased_width(from, to, eased), -1);
        },
        move |w| {
            w.set_size_request(to.max(0), -1);
            if let Some(cb) = on_complete.borrow_mut().take() {
                cb();
            }
        },
    );
}

pub fn animate_width_with_fade(
    widget: &gtk4::Widget,
    from: i32,
    to: i32,
    duration_ms: u64,
    on_complete: impl FnOnce() + 'static,
) {
    let fade = fade_for(from, to);
    let on_complete = RefCell::new(Some(on_complete));
    run_width_tick(
        widget,
        duration_ms,
        move |w| {
            if let Some(fade) = fade {
                w.set_opacity(start_opacity(fade));
            }
        },
        move |w, t| {
            let eased = Easing::EaseOutCubic.apply(t);
            w.set_size_request(eased_width(from, to, eased), -1);
            if let Some(fade) = fade {
                w.set_opacity(opacity_at(fade, eased));
            }
        },
        move |w| {
            w.set_size_request(to.max(0), -1);
            if let Some(fade) = fade {
                w.set_opacity(end_opacity(fade));
            }
            if let Some(cb) = on_complete.borrow_mut().take() {
                cb();
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eased_width_hits_endpoints_and_never_goes_negative() {
        assert_eq!(eased_width(0, 120, 0.0), 0);
        assert_eq!(eased_width(0, 120, 1.0), 120);
        assert_eq!(eased_width(120, 0, 1.0), 0);
        assert_eq!(eased_width(-40, 100, 0.0), 0);
        assert_eq!(eased_width(100, -30, 1.0), 0);
    }
    #[test]
    fn ease_out_cubic_stays_bounded_and_monotonic() {
        assert_eq!(Easing::EaseOutCubic.apply(0.0), 0.0);
        assert_eq!(Easing::EaseOutCubic.apply(1.0), 1.0);
        let mut previous = -1.0;
        for step in 0..=20 {
            let eased = Easing::EaseOutCubic.apply(step as f64 / 20.0);
            assert!((0.0..=1.0).contains(&eased));
            assert!(eased >= previous);
            previous = eased;
        }
    }
    #[test]
    fn fade_direction_follows_the_zero_endpoint() {
        assert_eq!(fade_for(0, 100), Some(Fade::In));
        assert_eq!(fade_for(100, 0), Some(Fade::Out));
        assert_eq!(fade_for(0, 0), Some(Fade::Out));
        assert_eq!(fade_for(30, 100), None);
        assert_eq!(fade_for(100, 30), None);
    }
    #[test]
    fn opacity_interpolation_reaches_exact_settled_values() {
        assert_eq!(start_opacity(Fade::In), 0.0);
        assert_eq!(end_opacity(Fade::In), 1.0);
        assert_eq!(start_opacity(Fade::Out), 1.0);
        assert_eq!(end_opacity(Fade::Out), 0.0);
        assert_eq!(opacity_at(Fade::In, 0.0), 0.0);
        assert_eq!(opacity_at(Fade::In, 1.0), 1.0);
        assert_eq!(opacity_at(Fade::Out, 0.0), 1.0);
        assert_eq!(opacity_at(Fade::Out, 1.0), 0.0);
        for step in 0..=10 {
            let eased = step as f64 / 10.0;
            let sum = opacity_at(Fade::In, eased) + opacity_at(Fade::Out, eased);
            assert!((sum - 1.0).abs() < 1e-9);
        }
    }
}
