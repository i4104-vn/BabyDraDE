use super::render::{
    capture_transition_images, create_lock_window, reverse_lock_transition, KeyboardRole,
    LockTransition,
};
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

static LOCK_SCREEN_ACTIVE: AtomicBool = AtomicBool::new(false);
static LOCK_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Queues a lock-screen request for the next bus drain.
pub(crate) fn request() {
    LOCK_REQUESTED.store(true, Ordering::Release);
}

/// Returns and clears the pending lock-screen request.
pub(crate) fn take_request() -> bool {
    LOCK_REQUESTED.swap(false, Ordering::AcqRel)
}

/// Shows the lock screen on every monitor using the shared GTK application.
pub(crate) fn show(app: &gtk4::Application) {
    if LOCK_SCREEN_ACTIVE.swap(true, Ordering::AcqRel) {
        return;
    }

    let Some(display) = gtk4::gdk::Display::default() else {
        tracing::warn!("cannot show lock screen: no GDK display");
        LOCK_SCREEN_ACTIVE.store(false, Ordering::Release);
        return;
    };

    let transition_paths = Rc::new(RefCell::new(Vec::new()));
    let transition_stacks = Rc::new(RefCell::new(Vec::<LockTransition>::new()));
    let windows = Rc::new(RefCell::new(Vec::<gtk4::ApplicationWindow>::new()));
    let unlock_started = Rc::new(Cell::new(false));

    let transition_images = capture_transition_images();
    *transition_paths.borrow_mut() = transition_images
        .iter()
        .filter_map(|image| image.clone())
        .collect();

    let stacks_on_unlock = transition_stacks.clone();
    let windows_on_unlock = windows.clone();
    let paths_on_unlock = transition_paths.clone();
    let on_unlock: Rc<dyn Fn()> = Rc::new(move || {
        if unlock_started.replace(true) {
            return;
        }

        let windows = windows_on_unlock.clone();
        let paths = paths_on_unlock.clone();
        reverse_lock_transition(
            stacks_on_unlock.borrow().clone(),
            Rc::new(move || {
                let windows = windows.clone();
                let paths = paths.clone();
                gtk4::glib::idle_add_local_once(move || {
                    let windows = windows.borrow().clone();
                    for window in &windows {
                        window.destroy();
                    }
                    for path in paths.borrow().iter() {
                        let _ = std::fs::remove_file(path);
                    }
                    LOCK_SCREEN_ACTIVE.store(false, Ordering::Release);
                });
            }),
        );
    });

    let monitors = display.monitors();
    let num_monitors = monitors.n_items();

    if num_monitors == 0 {
        let window = create_lock_window(
            app,
            None,
            KeyboardRole::Primary,
            transition_images.first().and_then(|image| image.as_deref()),
            transition_stacks.clone(),
            on_unlock,
        );
        windows.borrow_mut().push(window);
        return;
    }

    for i in 0..num_monitors {
        if let Some(monitor) = monitors
            .item(i)
            .and_then(|obj| obj.downcast::<gtk4::gdk::Monitor>().ok())
        {
            let role = if i == 0 {
                KeyboardRole::Primary
            } else {
                KeyboardRole::Secondary
            };
            let window = create_lock_window(
                app,
                Some(&monitor),
                role,
                transition_images
                    .get(i as usize)
                    .and_then(|image| image.as_deref()),
                transition_stacks.clone(),
                on_unlock.clone(),
            );
            windows.borrow_mut().push(window);
        }
    }

    if windows.borrow().is_empty() {
        let window = create_lock_window(
            app,
            None,
            KeyboardRole::Primary,
            transition_images.first().and_then(|image| image.as_deref()),
            transition_stacks.clone(),
            on_unlock,
        );
        windows.borrow_mut().push(window);
    }
}
