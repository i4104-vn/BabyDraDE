use gtk4::prelude::*;

pub(crate) fn interpolate(start: i32, target: i32, eased: f64) -> i32 {
    start + ((target - start) as f64 * eased) as i32
}

pub(crate) fn reveal_opacity(t: f64) -> f64 {
    ((t - 0.5) * 2.0).clamp(0.0, 1.0)
}

pub(crate) fn collapse_opacity(t: f64) -> f64 {
    (1.0 - (t - 0.5) * 2.0).clamp(0.0, 1.0)
}

pub(crate) fn child_collapse_opacity(t: f64) -> f64 {
    (1.0 - t * 2.0).clamp(0.0, 1.0)
}

pub(super) fn run_tick_animation<Init, Frame, Finish>(
    widget: &gtk4::Widget,
    duration_ms: u64,
    init: Init,
    frame: Frame,
    finish: Finish,
) where
    Init: FnOnce(&gtk4::Widget) + 'static,
    Frame: Fn(&gtk4::Widget, f64) + 'static,
    Finish: FnOnce(&gtk4::Widget) + 'static,
{
    let anim_gen = super::gen::next_anim_gen();
    init(widget);

    // The tick callback is an `Fn`, so keep the one-shot finish step behind a
    // RefCell and take it exactly once when the animation completes.
    let finish = std::cell::RefCell::new(Some(finish));
    let start_time = std::cell::Cell::new(0i64);
    let dur_us = duration_ms as i64 * 1000;

    widget.add_tick_callback(move |w, clock| {
        if super::gen::current_anim_gen() != anim_gen {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolation_hits_both_endpoints() {
        assert_eq!(interpolate(22, 300, 0.0), 22);
        assert_eq!(interpolate(22, 300, 1.0), 300);
        assert_eq!(interpolate(300, 22, 0.5), 161);
    }

    #[test]
    fn reveal_and_collapse_opacities_are_complementary() {
        for step in 0..=10 {
            let t = step as f64 / 10.0;
            assert!((reveal_opacity(t) + collapse_opacity(t) - 1.0).abs() < f64::EPSILON);
        }
    }

    #[test]
    fn child_collapse_finishes_at_half_progress() {
        assert_eq!(child_collapse_opacity(0.0), 1.0);
        assert_eq!(child_collapse_opacity(0.5), 0.0);
        assert_eq!(child_collapse_opacity(0.9), 0.0);
    }
}
