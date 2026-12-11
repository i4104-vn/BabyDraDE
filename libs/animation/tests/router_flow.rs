use animation::{
    AnimationRouter, AnimationSpec, AnimationTarget, GpuFrame, GpuRenderEngine, PlayOptions,
    SlotId, TargetBinding,
};
use common::enums::Easing;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

#[derive(Clone)]
struct FakeTarget {
    alive: Rc<Cell<bool>>,
    frames: Rc<RefCell<Vec<GpuFrame>>>,
}

impl FakeTarget {
    fn tracked() -> Self {
        Self {
            alive: Rc::new(Cell::new(true)),
            frames: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn kill(&self) {
        self.alive.set(false);
    }

    fn seen(&self) -> Vec<GpuFrame> {
        self.frames.borrow().clone()
    }
}

impl AnimationTarget for FakeTarget {
    fn present(&mut self, frame: &GpuFrame) {
        self.frames.borrow_mut().push(*frame);
    }

    fn is_alive(&self) -> bool {
        self.alive.get()
    }
}

fn at(base: Instant, millis: u64) -> Instant {
    base + Duration::from_millis(millis)
}

fn fade_spec(duration: Duration) -> AnimationSpec {
    animation::fade(0.0, 1.0, duration, Easing::Linear)
}

fn drain(router: &mut AnimationRouter) -> usize {
    let pending = router.take_pending();
    let count = pending.len();
    for callback in pending {
        callback();
    }
    count
}

#[test]
fn spec_flows_through_the_router_into_frames_and_completes_once() {
    let base = Instant::now();
    let mut router = AnimationRouter::new(GpuRenderEngine::new());
    let target = FakeTarget::tracked();
    let probe = target.clone();
    let completions = Rc::new(Cell::new(0));
    let counter = Rc::clone(&completions);

    let handle = router.play_at(
        base,
        fade_spec(Duration::from_millis(50)),
        vec![TargetBinding::new(SlotId::MAIN, target)],
        PlayOptions::new().on_complete(move || counter.set(counter.get() + 1)),
    );
    assert!(router.is_running(handle));

    assert!(router.advance(at(base, 25)));
    let first = probe.seen();
    assert_eq!(first.len(), 1);
    assert!((first[0].opacity - 0.5).abs() < 1e-9);
    assert!(router.is_running(handle));

    assert!(!router.advance(at(base, 50)));
    let frames = probe.seen();
    assert_eq!(frames.len(), 2);
    assert!(frames[0].opacity < frames[1].opacity);
    assert!((frames[1].opacity - 1.0).abs() < 1e-9);
    assert!(!router.is_running(handle));

    assert_eq!(drain(&mut router), 1);
    assert_eq!(completions.get(), 1);

    let _ = router.advance(at(base, 100));
    assert_eq!(drain(&mut router), 0);
    assert_eq!(completions.get(), 1);
    assert_eq!(probe.seen().len(), 2);
}

#[test]
fn cancel_fires_on_cancel_once_and_the_target_stops_receiving() {
    let base = Instant::now();
    let mut router = AnimationRouter::new(GpuRenderEngine::new());
    let target = FakeTarget::tracked();
    let probe = target.clone();
    let cancels = Rc::new(Cell::new(0));
    let counter = Rc::clone(&cancels);

    let handle = router.play_at(
        base,
        fade_spec(Duration::from_millis(500)),
        vec![TargetBinding::new(SlotId::MAIN, target)],
        PlayOptions::new().on_cancel(move || counter.set(counter.get() + 1)),
    );
    assert!(router.is_running(handle));

    assert!(router.advance(at(base, 16)));
    assert_eq!(probe.seen().len(), 1);

    router.cancel(handle);
    assert!(!router.is_running(handle));
    assert_eq!(drain(&mut router), 1);
    assert_eq!(cancels.get(), 1);

    let delivered = probe.seen().len();
    let _ = router.advance(at(base, 32));
    assert_eq!(probe.seen().len(), delivered);
    assert_eq!(drain(&mut router), 0);
    assert_eq!(cancels.get(), 1);
}

#[test]
fn a_dead_target_cancels_the_flow_on_the_next_advance() {
    let base = Instant::now();
    let mut router = AnimationRouter::new(GpuRenderEngine::new());
    let target = FakeTarget::tracked();
    let probe = target.clone();
    let cancels = Rc::new(Cell::new(0));
    let counter = Rc::clone(&cancels);

    let handle = router.play_at(
        base,
        fade_spec(Duration::from_millis(500)),
        vec![TargetBinding::new(SlotId::MAIN, target)],
        PlayOptions::new().on_cancel(move || counter.set(counter.get() + 1)),
    );

    assert!(router.advance(at(base, 16)));
    assert_eq!(probe.seen().len(), 1);

    probe.kill();
    let _ = router.advance(at(base, 32));
    assert!(!router.is_running(handle));
    assert_eq!(drain(&mut router), 1);
    assert_eq!(cancels.get(), 1);
    assert_eq!(probe.seen().len(), 1);
}
