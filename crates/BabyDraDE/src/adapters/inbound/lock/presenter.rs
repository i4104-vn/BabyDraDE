use super::transition::{reverse_lock_transition, LockTransition};
use super::window::create_lock_window;
use crate::application::commands::lock::AuthenticateHandler;
use crate::application::ports::{CapturePort, DesktopPort, LockScreenPresenter};
use crate::domain::ports::PasswordVerifier;
use common::constants::lock::LOCK_FADE_OUT_DURATION;
use common::enums::LockKeyboardRole;
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

pub struct GtkLockPresenter<V: PasswordVerifier + Send + Sync + 'static> {
    app: gtk4::Application,
    auth: Arc<AuthenticateHandler<V>>,
    desktop: Arc<dyn DesktopPort>,
    #[allow(dead_code)]
    capture: Arc<dyn CapturePort>,
}

impl<V: PasswordVerifier + Send + Sync + 'static> GtkLockPresenter<V> {
    pub fn new(
        app: gtk4::Application,
        auth: AuthenticateHandler<V>,
        desktop: Arc<dyn DesktopPort>,
        capture: Arc<dyn CapturePort>,
    ) -> Self {
        Self {
            app,
            auth: Arc::new(auth),
            desktop,
            capture,
        }
    }
}

impl<V: PasswordVerifier + Send + Sync + 'static> LockScreenPresenter for GtkLockPresenter<V> {
    fn present(&self, on_unlocked: Rc<dyn Fn()>) -> bool {
        let Some(display) = gtk4::gdk::Display::default() else {
            tracing::warn!("cannot show lock screen: no GDK display");
            return false;
        };

        let transitions = Rc::new(RefCell::new(Vec::<LockTransition>::new()));
        let windows = Rc::new(RefCell::new(Vec::<gtk4::ApplicationWindow>::new()));
        let unlock_started = Rc::new(Cell::new(false));

        let transitions_on_unlock = transitions.clone();
        let windows_on_unlock = windows.clone();
        let on_unlock: Rc<dyn Fn()> = Rc::new(move || {
            if unlock_started.replace(true) {
                return;
            }

            let windows_to_destroy = windows_on_unlock.borrow().clone();
            let on_unlocked_done = on_unlocked.clone();
            if crate::adapters::outbound::protocol::notify_lock_exiting() {
                let finish_delay = LOCK_FADE_OUT_DURATION + Duration::from_millis(20);
                gtk4::glib::timeout_add_local_once(finish_delay, move || {
                    for window in &windows_to_destroy {
                        window.destroy();
                    }
                    on_unlocked_done();
                });
            } else {
                reverse_lock_transition(
                    transitions_on_unlock.borrow().clone(),
                    Rc::new(move || {
                        let windows = windows_to_destroy.clone();
                        let on_unlocked_done = on_unlocked_done.clone();
                        gtk4::glib::idle_add_local_once(move || {
                            for window in &windows {
                                window.destroy();
                            }
                            on_unlocked_done();
                        });
                    }),
                );
            }
        });

        let monitors = display.monitors();
        let num_monitors = monitors.n_items();

        let mut created_transitions = Vec::new();
        let mut created_windows = Vec::new();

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
                    &mut created_transitions,
                    self.auth.clone(),
                    on_unlock.clone(),
                    self.desktop.clone(),
                );
                created_windows.push(window);
            }
        }

        if created_windows.is_empty() {
            let window = create_lock_window(
                &self.app,
                None,
                LockKeyboardRole::Primary,
                &mut created_transitions,
                self.auth.clone(),
                on_unlock,
                self.desktop.clone(),
            );
            created_windows.push(window);
        }

        *transitions.borrow_mut() = created_transitions;
        *windows.borrow_mut() = created_windows;

        true
    }
}
