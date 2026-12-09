use crate::adapters::gpu::GpuRenderEngine;
use crate::application::{
    AnimationHandle, AnimationRouter, PlayOptions, SourceBinding, TargetBinding,
};
use crate::domain::{AnimationSpec, GpuFrame, SlotId};
use std::cell::{Cell, RefCell};
use std::time::Instant;

thread_local! {
    static ROUTER: RefCell<AnimationRouter> =
        RefCell::new(AnimationRouter::new(GpuRenderEngine::new()));
    static LAST_ADVANCED_FRAME: Cell<Option<i64>> = const { Cell::new(None) };
}

pub(super) fn play(
    animation: AnimationSpec,
    bindings: Vec<TargetBinding>,
    options: PlayOptions,
) -> AnimationHandle {
    ROUTER.with(|cell| {
        cell.borrow_mut()
            .play_at(Instant::now(), animation, bindings, options)
    })
}

pub(super) fn play_sources(bindings: Vec<SourceBinding>, options: PlayOptions) -> AnimationHandle {
    ROUTER.with(|cell| cell.borrow_mut().play_sources(bindings, options))
}

pub(super) fn sample(handle: AnimationHandle, slot: SlotId) -> Option<GpuFrame> {
    ROUTER.with(|cell| cell.borrow().sample(handle, slot, Instant::now()))
}

pub(super) fn cancel(handle: AnimationHandle) {
    ROUTER.with(|cell| cell.borrow_mut().cancel(handle));
    flush_pending();
}

pub(super) fn advance(handle: AnimationHandle) -> bool {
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

pub(super) fn is_running(handle: AnimationHandle) -> bool {
    ROUTER.with(|cell| cell.borrow().is_running(handle))
}

pub(super) fn advance_frame(frame_key: i64) {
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

pub(super) fn should_advance(frame_key: i64, last_frame: Option<i64>) -> bool {
    last_frame != Some(frame_key)
}

pub(super) fn flush_pending() {
    let callbacks = ROUTER.with(|cell| cell.borrow_mut().take_pending());
    for callback in callbacks {
        callback();
    }
}

#[cfg(test)]
pub(super) fn reset() {
    LAST_ADVANCED_FRAME.set(None);
    ROUTER.with(|cell| {
        *cell.borrow_mut() = AnimationRouter::new(GpuRenderEngine::new());
    });
}

#[cfg(test)]
pub(super) fn frame_stamp() -> Option<i64> {
    LAST_ADVANCED_FRAME.get()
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

    fn play_into_router(spec: AnimationSpec, target: CountingTarget) -> AnimationHandle {
        play(
            spec,
            vec![TargetBinding::new(SlotId::MAIN, target)],
            PlayOptions::new(),
        )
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
        reset();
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
        reset();
    }

    #[test]
    fn a_dry_driver_resets_the_frame_stamp_for_the_next_play() {
        reset();
        let (target, counter) = counting_target();
        let handle = play_into_router(long_spec(), target);

        advance_frame(1_000);
        assert_eq!(frame_stamp(), Some(1_000));

        advance_frame(1_000);
        assert_eq!(frame_stamp(), Some(1_000));
        assert_eq!(counter.get(), 1);

        cancel(handle);
        advance_frame(2_000);
        assert_eq!(frame_stamp(), None);

        let (next_target, next_counter) = counting_target();
        let _ = play_into_router(long_spec(), next_target);
        advance_frame(2_000);
        assert_eq!(next_counter.get(), 1);
        reset();
    }
}
