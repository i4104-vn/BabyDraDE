use super::super::grouping::{app_identity, has_stable_identity};
use super::super::presentation::{refresh_usage_label, update_app_icon};
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use common::enums::SwitcherDirection;
use common::protocol::ActiveWindowInfo;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Box, Image, Label};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub(super) struct ActiveAppPollTargets {
    pub(super) current_info: Rc<RefCell<ActiveWindowInfo>>,
    pub(super) icon: Image,
    pub(super) label: Label,
    pub(super) usage_label: Label,
    pub(super) app_box: Box,
    pub(super) usage_box: Box,
}

pub(super) fn attach_scroll_switcher(container: &Box, commands: Arc<dyn TopbarCommandPort>) {
    let scroll_commands = commands.clone();
    let scroll_generation = Rc::new(Cell::new(0u64));
    let last_scroll_step = Rc::new(RefCell::new(None::<Instant>));
    let scroll = gtk4::EventControllerScroll::new(gtk4::EventControllerScrollFlags::VERTICAL);
    scroll.connect_scroll(move |_, _dx, dy| {
        if dy == 0.0 {
            return glib::Propagation::Proceed;
        }
        let now = Instant::now();
        let step_due = last_scroll_step
            .borrow()
            .is_none_or(|at| at.elapsed() >= Duration::from_millis(80));
        if step_due {
            let direction = if dy < 0.0 {
                SwitcherDirection::Backward
            } else {
                SwitcherDirection::Forward
            };
            scroll_commands.cycle_windows(direction);
            *last_scroll_step.borrow_mut() = Some(now);
        }
        let generation = scroll_generation.get().wrapping_add(1);
        scroll_generation.set(generation);
        let generation_cell = scroll_generation.clone();
        let commit_commands = commands.clone();
        glib::timeout_add_local_once(Duration::from_millis(200), move || {
            if generation_cell.get() == generation {
                commit_commands.commit_window_cycle();
            }
        });
        glib::Propagation::Stop
    });
    container.add_controller(scroll);
}

pub(super) fn start_active_window_poller(
    reader: Arc<dyn TopbarReadPort>,
    targets: ActiveAppPollTargets,
) {
    let last_usage_poll = Rc::new(RefCell::new(Some(Instant::now())));
    glib::timeout_add_local(Duration::from_millis(150), move || {
        let latest = reader.active_window().unwrap_or_default();
        let previous = targets.current_info.borrow().clone();
        let identity_changed = app_identity(&previous) != app_identity(&latest);
        let title_changed = previous.title != latest.title;
        let has_app = !latest.is_empty();

        if identity_changed {
            *targets.current_info.borrow_mut() = latest.clone();
            targets.app_box.set_visible(has_app);
            if has_app {
                let display_name = reader.app_display_name(&latest);
                update_app_icon(
                    &targets.icon,
                    &latest.app_id,
                    &latest.title,
                    latest.process_id,
                );
                targets.label.set_label(&display_name);
                refresh_usage_label(&reader, &targets.usage_label, &targets.usage_box, &latest);
                *last_usage_poll.borrow_mut() = Some(Instant::now());
            } else {
                targets.label.set_label("");
                targets.usage_label.set_label("");
                targets.usage_box.set_visible(false);
                *last_usage_poll.borrow_mut() = None;
            }
        } else if title_changed {
            *targets.current_info.borrow_mut() = latest.clone();
            if has_app && !has_stable_identity(&latest) {
                let display_name = reader.app_display_name(&latest);
                update_app_icon(
                    &targets.icon,
                    &latest.app_id,
                    &latest.title,
                    latest.process_id,
                );
                targets.label.set_label(&display_name);
            }
        }

        if has_app {
            let usage_due = last_usage_poll
                .borrow()
                .is_none_or(|at| at.elapsed() >= Duration::from_secs(2));
            if usage_due {
                refresh_usage_label(&reader, &targets.usage_label, &targets.usage_box, &latest);
                *last_usage_poll.borrow_mut() = Some(Instant::now());
            }
        }

        glib::ControlFlow::Continue
    });
}
