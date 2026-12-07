use crate::adapters::inbound::topbar::island::engine::IslandEngine;
use animation::gtk::{island_animate_size, island_zoom_in_cb, island_zoom_out_cb};
use common::constants::topbar::{MOTION_COLLAPSE_MS, MOTION_EXPAND_MS};
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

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
    let rc_on_complete = engine_rc.clone();

    if cur_w <= 0 || cur_h <= 0 {
        island_zoom_in_cb(capsule.upcast_ref(), tw, th, MOTION_EXPAND_MS, move || {
            if let Ok(core) = rc_on_complete.try_borrow_mut() {
                core.animating.set(false);
                core.last_size.set(Some((tw, th)));
            }
        });
    } else {
        island_animate_size(
            capsule.upcast_ref(),
            cur_w,
            tw,
            cur_h,
            th,
            MOTION_EXPAND_MS,
            move || {
                if let Ok(core) = rc_on_complete.try_borrow_mut() {
                    core.animating.set(false);
                    core.last_size.set(Some((tw, th)));
                }
            },
        );
    }
}

fn animate_collapse(engine: &mut IslandEngine, engine_rc: &Rc<RefCell<IslandEngine>>) {
    engine.animating.set(true);
    let capsule = engine.capsule.clone();
    let cur_w = capsule.width().max(1);
    let rc_on_complete = engine_rc.clone();

    island_zoom_out_cb(
        capsule.upcast_ref(),
        cur_w,
        MOTION_COLLAPSE_MS,
        true,
        move || {
            if let Ok(mut core) = rc_on_complete.try_borrow_mut() {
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
        },
    );
}
