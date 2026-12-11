use crate::adapters::gtk::runtime;
use crate::adapters::gtk::GtkGpuTarget;
use crate::application::{AnimationHandle, PlayOptions, SourceBinding, TargetBinding};
use crate::domain::{AnimationSource, AnimationSpec, GpuFrame, SlotId};
use gtk4::glib;
use gtk4::prelude::*;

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
    let handle = runtime::play(animation, bindings, options);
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
    let handle = runtime::play_sources(bindings, options);
    drive(handle, clock)
}

#[must_use]
pub fn sample(handle: AnimationHandle, slot: SlotId) -> Option<GpuFrame> {
    runtime::sample(handle, slot)
}

pub fn cancel(handle: AnimationHandle) {
    runtime::cancel(handle);
}

fn drive(handle: AnimationHandle, clock: Option<gtk4::Widget>) -> AnimationHandle {
    if !runtime::advance(handle) {
        return handle;
    }
    let Some(clock) = clock else {
        cancel(handle);
        return handle;
    };
    clock.add_tick_callback(move |_, frame_clock| {
        runtime::advance_frame(frame_clock.frame_time());
        if runtime::is_running(handle) {
            glib::ControlFlow::Continue
        } else {
            glib::ControlFlow::Break
        }
    });
    handle
}
