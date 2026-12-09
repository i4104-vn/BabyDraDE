use crate::adapters::gpu::GpuRenderEngine;
use crate::adapters::gtk::GtkGpuTarget;
use crate::application::{
    AnimationHandle, AnimationRouter, PlayOptions, SourceBinding, TargetBinding,
};
use crate::domain::{AnimationSource, AnimationSpec, GpuFrame, SlotId};
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::time::Instant;

thread_local! {
    static ROUTER: RefCell<AnimationRouter> =
        RefCell::new(AnimationRouter::new(GpuRenderEngine::new()));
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
        .map(|(slot, source, widget)| SourceBinding::new(slot, source, GtkGpuTarget::new(widget)))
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
    clock.add_tick_callback(move |_, _| {
        if advance(handle) {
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

fn flush_pending() {
    let callbacks = ROUTER.with(|cell| cell.borrow_mut().take_pending());
    for callback in callbacks {
        callback();
    }
}
