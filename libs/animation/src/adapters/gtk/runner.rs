use crate::adapters::gpu::GpuRenderEngine;
use crate::adapters::gtk::GtkGpuTarget;
use crate::application::{
    AnimationHandle, AnimationRouter, PlayOptions, SourceBinding, TargetBinding,
};
use crate::domain::{AnimationSource, AnimationSpec, GpuFrame, SlotId};
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::time::Instant;

thread_local! {
    static ROUTER: RefCell<AnimationRouter> =
        RefCell::new(AnimationRouter::new(GpuRenderEngine::new()));
    static LAST_ADVANCED_FRAME: Cell<Option<i64>> = const { Cell::new(None) };
}

pub fn play(
    widget: &impl IsA<gtk4::Widget>,
    animation: AnimationSpec,
    options: PlayOptions,
) -> AnimationHandle {
    play_all(
        animation,
        [(SlotId::MAIN, widget.clone().upcast::<gtk4::Widget>())],
        options,
    )
}

pub fn play_all(
    animation: AnimationSpec,
    targets: impl IntoIterator<Item = (SlotId, gtk4::Widget)>,
    options: PlayOptions,
) -> AnimationHandle {
    let targets = targets.into_iter().collect::<Vec<_>>();
    let clock = targets.first().map(|(_, widget)| widget.clone());
    let bindings = targets
        .into_iter()
        .map(|(slot, widget)| TargetBinding::new(slot, GtkGpuTarget::new(widget)))
        .collect();
    let handle = ROUTER.with(|cell| {
        cell.borrow_mut()
            .play_at(Instant::now(), animation, bindings, options)
    });
    drive(handle, clock)
}

pub fn play_source(
    widget: &impl IsA<gtk4::Widget>,
    source: impl AnimationSource + 'static,
    options: PlayOptions,
) -> AnimationHandle {
    play_sources(
        vec![(
            SlotId::MAIN,
            Box::new(source) as Box<dyn AnimationSource>,
            widget.clone().upcast::<gtk4::Widget>(),
        )],
        options,
    )
}

pub fn play_sources(
    sources: Vec<(SlotId, Box<dyn AnimationSource>, gtk4::Widget)>,
    options: PlayOptions,
) -> AnimationHandle {
    let clock = sources.first().map(|(_, _, widget)| widget.clone());
    let bindings = sources
        .into_iter()
        .map(|(slot, source, widget)| {
            SourceBinding::from_boxed(slot, source, GtkGpuTarget::new(widget))
        })
        .collect();
    let handle = ROUTER.with(|cell| cell.borrow_mut().play_sources(bindings, options));
    drive(handle, clock)
}

#[must_use]
pub fn sample(handle: AnimationHandle, slot: SlotId) -> Option<GpuFrame> {
    ROUTER.with(|cell| cell.borrow().sample(handle, slot, Instant::now()))
}

pub fn cancel(handle: AnimationHandle) {
    ROUTER.with(|cell| cell.borrow_mut().cancel(handle));
    flush_pending();
}

fn drive(handle: AnimationHandle, clock: Option<gtk4::Widget>) -> AnimationHandle {
    if !advance(handle) {
        return handle;
    }
    let Some(clock) = clock else {
        cancel(handle);
        return handle;
    };
    clock.add_tick_callback(move |_, frame_clock| {
        advance_frame(frame_clock.frame_time());
        if ROUTER.with(|cell| cell.borrow().is_running(handle)) {
            glib::ControlFlow::Continue
        } else {
            glib::ControlFlow::Break
        }
    });
    handle
}

fn advance(handle: AnimationHandle) -> bool {
    let (running, callbacks) = ROUTER.with(|cell| {
        let mut router = cell.borrow_mut();
        let _ = router.advance(Instant::now());
        let running = router.is_running(handle);
        (running, router.take_pending())
    });
    for callback in callbacks {
        callback();
    }
    running
}

fn advance_frame(frame_key: i64) {
    if !should_advance(frame_key, LAST_ADVANCED_FRAME.get()) {
        return;
    }
    let (running, callbacks) = ROUTER.with(|cell| {
        let mut router = cell.borrow_mut();
        let running = router.advance(Instant::now());
        (running, router.take_pending())
    });
    LAST_ADVANCED_FRAME.set(running.then_some(frame_key));
    for callback in callbacks {
        callback();
    }
}

fn should_advance(frame_key: i64, last_frame: Option<i64>) -> bool {
    last_frame != Some(frame_key)
}

fn flush_pending() {
    let callbacks = ROUTER.with(|cell| cell.borrow_mut().take_pending());
    for callback in callbacks {
        callback();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::AnimationTarget;
    use common::enums::Easing;
    use common::GpuProperty;
    use std::rc::Rc;
    use std::time::Duration;

    struct CountingTarget {
        presentations: Rc<Cell<usize>>,
    }

    impl AnimationTarget for CountingTarget {
        fn present(&mut self, _frame: &GpuFrame) {
            self.presentations.set(self.presentations.get() + 1);
        }
    }

    fn long_spec() -> AnimationSpec {
        let mut spec = AnimationSpec::single(SlotId::MAIN);
        spec.layer(SlotId::MAIN).animate(
            GpuProperty::Opacity,
            0.5,
            Duration::from_secs(5),
            Easing::Linear,
        );
        spec
    }

    fn counting_target() -> (CountingTarget, Rc<Cell<usize>>) {
        let presentations = Rc::new(Cell::new(0));
        let target = CountingTarget {
            presentations: Rc::clone(&presentations),
        };
        (target, presentations)
    }

    fn reset_driver() {
        LAST_ADVANCED_FRAME.set(None);
        ROUTER.with(|cell| {
            *cell.borrow_mut() = AnimationRouter::new(GpuRenderEngine::new());
        });
    }

    fn play_into_router(spec: AnimationSpec, target: CountingTarget) -> AnimationHandle {
        ROUTER.with(|cell| {
            cell.borrow_mut().play_at(
                Instant::now(),
                spec,
                vec![TargetBinding::new(SlotId::MAIN, target)],
                PlayOptions::new(),
            )
        })
    }

    #[test]
    fn the_first_callback_of_a_frame_advances() {
        assert!(should_advance(1_000, None));
    }

    #[test]
    fn the_second_callback_of_the_same_frame_skips() {
        assert!(!should_advance(1_000, Some(1_000)));
    }

    #[test]
    fn a_new_frame_advances_again() {
        assert!(should_advance(2_000, Some(1_000)));
    }

    #[test]
    fn a_reset_after_the_driver_stops_advances_the_same_key_again() {
        assert!(!should_advance(1_000, Some(1_000)));
        assert!(should_advance(1_000, None));
    }

    #[test]
    fn two_concurrent_animations_present_each_target_once_per_frame() {
        reset_driver();
        let (target_a, counter_a) = counting_target();
        let (target_b, counter_b) = counting_target();
        let _ = play_into_router(long_spec(), target_a);
        let _ = play_into_router(long_spec(), target_b);

        advance_frame(1_000);
        advance_frame(1_000);
        assert_eq!(counter_a.get(), 1);
        assert_eq!(counter_b.get(), 1);

        advance_frame(2_000);
        assert_eq!(counter_a.get(), 2);
        assert_eq!(counter_b.get(), 2);
        reset_driver();
    }

    #[test]
    fn a_dry_driver_resets_the_frame_stamp_for_the_next_play() {
        reset_driver();
        let (target, counter) = counting_target();
        let handle = play_into_router(long_spec(), target);

        advance_frame(1_000);
        assert_eq!(LAST_ADVANCED_FRAME.get(), Some(1_000));

        advance_frame(1_000);
        assert_eq!(LAST_ADVANCED_FRAME.get(), Some(1_000));
        assert_eq!(counter.get(), 1);

        ROUTER.with(|cell| cell.borrow_mut().cancel(handle));
        advance_frame(2_000);
        assert_eq!(LAST_ADVANCED_FRAME.get(), None);

        let (next_target, next_counter) = counting_target();
        let _ = play_into_router(long_spec(), next_target);
        advance_frame(2_000);
        assert_eq!(next_counter.get(), 1);
        reset_driver();
    }
}
