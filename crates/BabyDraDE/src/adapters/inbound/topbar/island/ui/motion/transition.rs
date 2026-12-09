use crate::adapters::inbound::topbar::island::engine::IslandEngine;
use animation::gtk::{play, play_all, AnimationGeneration, PlayOptions};
use animation::SlotId;
use common::constants::island::CAPSULE_MIN_HEIGHT;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

thread_local! {
    static ISLAND_ANIMATION: AnimationGeneration = AnimationGeneration::new();
}

pub(crate) fn apply_transition(
    engine: &mut IslandEngine,
    desired: Option<usize>,
    engine_rc: &Rc<RefCell<IslandEngine>>,
) {
    if desired.is_none() {
        let mut next = engine.capsule.first_child();
        while let Some(child) = next {
            next = child.next_sibling();
            if let Some(popover) = child.downcast_ref::<gtk4::Popover>() {
                if popover.is_visible() {
                    popover.popdown();
                }
            }
        }
    }

    if let Some(prev) = engine.displayed {
        if desired.is_some() {
            if let Some(cls) = engine.displayed_class.take() {
                engine.capsule.remove_css_class(cls);
            }
        }
        let view = &engine.views[prev];
        view.state.end_display(Instant::now());
        view.container.set_visible(false);
        if let Ok(mut feature) = view.feature.try_borrow_mut() {
            feature.on_hide();
        }
    }
    engine.displayed = desired;

    match desired {
        Some(w) => {
            let now = Instant::now();
            let (class, size) = {
                let view = &engine.views[w];
                view.container.set_visible(true);
                view.container.set_opacity(1.0);
                view.state.begin_display(now);
                if let Ok(mut feature) = view.feature.try_borrow_mut() {
                    feature.on_show();
                }
                let feature = view.feature.borrow();
                (feature.capsule_class(), feature.size())
            };
            if let Some(cls) = class {
                engine.capsule.add_css_class(cls);
            }
            engine.displayed_class = class;
            animate_expand(engine, size, engine_rc);
        }
        None => animate_collapse(engine, engine_rc),
    }
}

fn animate_expand(
    engine: &mut IslandEngine,
    target: (i32, i32),
    engine_rc: &Rc<RefCell<IslandEngine>>,
) {
    engine.animating.set(true);
    let capsule = engine.capsule.clone();
    let (tw, th) = target;
    let cur_w = capsule.width().max(0);
    let cur_h = capsule.height().max(0);
    let guard = ISLAND_ANIMATION.with(AnimationGeneration::begin);

    if cur_w <= 0 || cur_h <= 0 {
        let spec = crate::domain::motion::island_expand(tw, th);

        capsule.set_opacity(1.0);
        capsule.set_visible(true);
        capsule.set_size_request(tw.max(0).max(th.max(0)), th);
        let child = capsule.first_child();
        if let Some(child) = child.as_ref() {
            child.set_opacity(0.0);
        }

        let mut animations = vec![(SlotId::MAIN, capsule.clone().upcast::<gtk4::Widget>())];
        if let Some(child) = child.as_ref() {
            animations.push((SlotId::CONTENT, child.clone().upcast::<gtk4::Widget>()));
        }

        let finish_capsule = capsule.clone();
        let finish_child = child.clone();
        let cancel_capsule = capsule;
        let cancel_child = child;
        let settle = engine_rc.clone();
        play_all(
            spec,
            animations,
            PlayOptions::new()
                .on_complete(move || {
                    finish_capsule.set_size_request(tw, th);
                    finish_capsule.set_opacity(1.0);
                    if let Some(child) = finish_child {
                        child.set_opacity(1.0);
                    }
                    if let Ok(core) = settle.try_borrow_mut() {
                        core.animating.set(false);
                        core.last_size.set(Some((tw, th)));
                    }
                })
                .on_cancel(move || {
                    cancel_capsule.set_opacity(1.0);
                    if let Some(child) = cancel_child {
                        child.set_opacity(1.0);
                    }
                })
                .cancel(guard),
        );
    } else {
        let spec = crate::domain::motion::island_resize(cur_w, cur_h, tw, th);
        capsule.set_size_request(cur_w.max(0).max(tw.max(0)), cur_h.max(0).max(th.max(0)));
        capsule.set_opacity(1.0);
        capsule.set_visible(true);
        let child = capsule.first_child();

        let finish_capsule = capsule.clone();
        let finish_child = child.clone();
        let cancel_capsule = capsule.clone();
        let cancel_child = child;
        let settle = engine_rc.clone();
        play(
            capsule.upcast_ref::<gtk4::Widget>(),
            spec,
            PlayOptions::new()
                .on_complete(move || {
                    finish_capsule.set_size_request(tw, th);
                    let target_opacity = if tw == 0 || th == 0 { 0.0 } else { 1.0 };
                    finish_capsule.set_opacity(target_opacity);
                    if let Some(child) = finish_child {
                        child.set_opacity(target_opacity);
                    }
                    if let Ok(core) = settle.try_borrow_mut() {
                        core.animating.set(false);
                        core.last_size.set(Some((tw, th)));
                    }
                })
                .on_cancel(move || {
                    cancel_capsule.set_size_request(cur_w, cur_h);
                    cancel_capsule.set_opacity(1.0);
                    if let Some(child) = cancel_child {
                        child.set_opacity(1.0);
                    }
                })
                .cancel(guard),
        );
    }
}

fn animate_collapse(engine: &mut IslandEngine, engine_rc: &Rc<RefCell<IslandEngine>>) {
    engine.animating.set(true);
    let capsule = engine.capsule.clone();
    let cur_w = capsule.width().max(1);
    let start_height = capsule.height().max(CAPSULE_MIN_HEIGHT);
    let start_width = capsule.width().max(start_height).max(cur_w.max(0));
    let guard = ISLAND_ANIMATION.with(AnimationGeneration::begin);
    let spec = crate::domain::motion::island_collapse(start_width, start_height, cur_w);

    capsule.set_size_request(start_width, start_height);
    capsule.set_opacity(1.0);
    let child = capsule.first_child();
    if let Some(child) = child.as_ref() {
        child.set_opacity(1.0);
    }

    let mut animations = vec![(SlotId::MAIN, capsule.clone().upcast::<gtk4::Widget>())];
    if let Some(child) = child.as_ref() {
        animations.push((SlotId::CONTENT, child.clone().upcast::<gtk4::Widget>()));
    }

    let finish_capsule = capsule.clone();
    let finish_child = child.clone();
    let cancel_capsule = capsule;
    let cancel_child = child;
    let settle = engine_rc.clone();
    play_all(
        spec,
        animations,
        PlayOptions::new()
            .on_complete(move || {
                finish_capsule.set_size_request(0, 0);
                finish_capsule.set_opacity(0.0);
                if let Some(child) = finish_child {
                    child.set_opacity(0.0);
                }
                finish_capsule.set_visible(false);
                if let Ok(mut core) = settle.try_borrow_mut() {
                    if core.displayed.is_none() {
                        core.animating.set(false);
                        core.last_size.set(None);
                        if let Some(cls) = core.displayed_class.take() {
                            core.capsule.remove_css_class(cls);
                        }
                        core.capsule.remove_css_class("active-music");
                        core.capsule.remove_css_class("notification-mode");
                    }
                }
            })
            .on_cancel(move || {
                cancel_capsule.set_opacity(1.0);
                if let Some(child) = cancel_child {
                    child.set_opacity(1.0);
                }
            })
            .cancel(guard),
    );
}
