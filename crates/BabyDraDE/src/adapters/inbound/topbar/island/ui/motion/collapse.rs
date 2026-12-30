use crate::adapters::inbound::topbar::island::engine::IslandEngine;
use animation::gtk::AnimationGeneration;
use animation::Cancel;
use common::constants::island::CAPSULE_MIN_HEIGHT;
use common::constants::topbar::MOTION_EXPAND_MS;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub(super) fn animate_collapse(
    engine: &mut IslandEngine,
    engine_rc: &Rc<RefCell<IslandEngine>>,
    animation: &AnimationGeneration,
) {
    engine.animating.set(true);
    let capsule = engine.capsule.clone();
    let start_height = capsule.height().max(CAPSULE_MIN_HEIGHT);
    let start_width = capsule.width().max(start_height);
    let guard = animation.begin();
    let duration = Duration::from_millis(MOTION_EXPAND_MS);

    capsule.set_size_request(start_width, start_height);
    capsule.set_opacity(1.0);
    let child = capsule.first_child();
    if let Some(child) = child.as_ref() {
        child.set_opacity(1.0);
    }

    let settle = engine_rc.clone();
    let start = Instant::now();
    glib::timeout_add_local(Duration::from_millis(16), move || {
        if guard.is_cancelled() {
            capsule.set_opacity(1.0);
            if let Some(child) = child.as_ref() {
                child.set_opacity(1.0);
            }
            return glib::ControlFlow::Break;
        }

        let elapsed = start.elapsed();
        let width =
            crate::domain::motion::island_collapse_width(start_width, start_height, elapsed);
        capsule.set_size_request(width.max(start_height), start_height);
        if let Some(child) = child.as_ref() {
            child.set_opacity(crate::domain::motion::island_collapse_content_opacity(
                elapsed,
            ));
        }

        if elapsed < duration {
            return glib::ControlFlow::Continue;
        }

        capsule.set_size_request(0, 0);
        capsule.set_opacity(0.0);
        if let Some(child) = child.as_ref() {
            child.set_opacity(0.0);
        }
        capsule.set_visible(false);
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
        glib::ControlFlow::Break
    });
}
