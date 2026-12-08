use super::transition::{reverse_lock_transition, LockTransition};
use super::wallpaper::capture_transition_images;
use super::window::create_lock_window;
use crate::application::commands::lock::AuthenticateHandler;
use crate::application::ports::{CapturePort, DesktopPort, LockScreenPresenter};
use crate::domain::ports::PasswordVerifier;
use common::enums::LockKeyboardRole;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

pub struct GtkLockPresenter<V: PasswordVerifier + 'static> {
    app: gtk4::Application,
    auth: Rc<AuthenticateHandler<V>>,
    desktop: Arc<dyn DesktopPort>,
    capture: Arc<dyn CapturePort>,
}

impl<V: PasswordVerifier + 'static> GtkLockPresenter<V> {
    pub fn new(
        app: gtk4::Application,
        auth: AuthenticateHandler<V>,
        desktop: Arc<dyn DesktopPort>,
        capture: Arc<dyn CapturePort>,
    ) -> Self {
        Self {
            app,
            auth: Rc::new(auth),
            desktop,
            capture,
        }
    }
}

impl<V: PasswordVerifier + 'static> LockScreenPresenter for GtkLockPresenter<V> {
    fn present(&self, on_unlocked: Rc<dyn Fn()>) -> bool {
        let Some(display) = gtk4::gdk::Display::default() else {
            tracing::warn!("cannot show lock screen: no GDK display");
            return false;
        };

        let transition_paths = Rc::new(RefCell::new(Vec::new()));
        let transition_stacks = Rc::new(RefCell::new(Vec::<LockTransition>::new()));
        let windows = Rc::new(RefCell::new(Vec::<gtk4::ApplicationWindow>::new()));
        let unlock_started = Rc::new(Cell::new(false));

        let transition_images = capture_transition_images(self.capture.as_ref());
        *transition_paths.borrow_mut() = transition_images
            .iter()
            .filter_map(|image| image.clone())
            .collect();

        let stacks_on_unlock = transition_stacks.clone();
        let windows_on_unlock = windows.clone();
        let paths_on_unlock = transition_paths.clone();
        let capture_on_unlock = self.capture.clone();
        let on_unlock: Rc<dyn Fn()> = Rc::new(move || {
            if unlock_started.replace(true) {
                return;
            }

            let windows = windows_on_unlock.borrow().clone();
            let windows_to_destroy = windows.clone();
            let paths = paths_on_unlock.clone();
            let on_unlocked_done = on_unlocked.clone();
            let capture = capture_on_unlock.clone();
            reverse_lock_transition(
                stacks_on_unlock.borrow().clone(),
                windows,
                Rc::new(move || {
                    let windows = windows_to_destroy.clone();
                    let paths = paths.clone();
                    let on_unlocked_done = on_unlocked_done.clone();
                    let capture = capture.clone();
                    gtk4::glib::idle_add_local_once(move || {
                        for window in &windows {
                            window.destroy();
                        }
                        for path in paths.borrow().iter() {
                            capture.remove(path);
                        }
                        on_unlocked_done();
                    });
                }),
            );
        });

        let monitors = display.monitors();
        let num_monitors = monitors.n_items();

        if num_monitors == 0 {
            let window = create_lock_window(
                &self.app,
                None,
                LockKeyboardRole::Primary,
                transition_images.first().and_then(|image| image.as_deref()),
                transition_stacks.clone(),
                self.auth.clone(),
                on_unlock,
                self.desktop.clone(),
            );
            windows.borrow_mut().push(window);
            return true;
        }

        for i in 0..num_monitors {
            if let Some(monitor) = monitors
                .item(i)
                .and_then(|obj| obj.downcast::<gtk4::gdk::Monitor>().ok())
            {
                let role = if i == 0 {
                    LockKeyboardRole::Primary
                } else {
                    LockKeyboardRole::Secondary
                };
                let window = create_lock_window(
                    &self.app,
                    Some(&monitor),
                    role,
                    transition_images
                        .get(i as usize)
                        .and_then(|image| image.as_deref()),
                    transition_stacks.clone(),
                    self.auth.clone(),
                    on_unlock.clone(),
                    self.desktop.clone(),
                );
                windows.borrow_mut().push(window);
            }
        }

        if windows.borrow().is_empty() {
            let window = create_lock_window(
                &self.app,
                None,
                LockKeyboardRole::Primary,
                transition_images.first().and_then(|image| image.as_deref()),
                transition_stacks.clone(),
                self.auth.clone(),
                on_unlock,
                self.desktop.clone(),
            );
            windows.borrow_mut().push(window);
        }

        true
    }
}
