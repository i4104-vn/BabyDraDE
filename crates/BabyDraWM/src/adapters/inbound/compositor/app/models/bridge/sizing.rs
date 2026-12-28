use crate::adapters::inbound::compositor::app::models::runtime::BabydraState;
use crate::adapters::inbound::compositor::modules::window::sizing::implementation::{
    cancel_minimizing_animation, default_smithay_position, is_window_exiting, lock_window_state,
    maximize_target, smithay_restore_target, start_window_minimizing, start_window_restoring,
    start_window_transition, to_pure_rect, to_smithay_rect, xdg_toplevel, Rectangle, Window,
    WlOutput, WlSurface, SERIAL_COUNTER,
};
impl BabydraState {
    pub(crate) fn fullscreen_window(&mut self, window: &Window, target_output: Option<WlOutput>) {
        let Some(toplevel) = window.toplevel() else {
            return;
        };

        self.unminimize_window(window);

        let current_loc = self
            .windows
            .space
            .element_location(window)
            .unwrap_or_else(default_smithay_position);
        let current_size = window.geometry().size;

        {
            let mut state_guard = lock_window_state(window);
            if state_guard.saved_location.is_none() {
                state_guard.saved_location = Some(current_loc);
                state_guard.saved_size = Some(current_size);
            }
        }

        let output = self
            .windows
            .space
            .outputs_for_element(window)
            .into_iter()
            .next()
            .or_else(|| self.windows.space.outputs().next().cloned());
        let Some(output) = output else {
            return;
        };
        let Some(output_geometry) = self.windows.space.output_geometry(&output) else {
            return;
        };

        self.windows
            .space
            .map_element(window.clone(), output_geometry.loc, true);
        self.windows.space.raise_element(window, true);

        toplevel.with_pending_state(|state| {
            state.states.set(xdg_toplevel::State::Fullscreen);
            state.size = Some(output_geometry.size);
            state.fullscreen_output = target_output;
        });
        toplevel.send_configure();

        start_window_transition(
            window,
            Rectangle::new(current_loc, current_size),
            Rectangle::new(output_geometry.loc, output_geometry.size),
        );
    }
    pub(crate) fn unfullscreen_window(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else {
            return;
        };

        let current_loc = self
            .windows
            .space
            .element_location(window)
            .unwrap_or_else(default_smithay_position);
        let current_size = window.geometry().size;

        let (saved_loc, saved_size) = {
            let mut state_guard = lock_window_state(window);
            (
                state_guard.saved_location.take(),
                state_guard.saved_size.take(),
            )
        };

        let (restore_loc, restore_size) =
            smithay_restore_target(saved_loc.zip(saved_size), current_size);
        self.windows
            .space
            .map_element(window.clone(), restore_loc, false);

        toplevel.with_pending_state(|state| {
            state.states.unset(xdg_toplevel::State::Fullscreen);
            state.fullscreen_output = None;
            state.size = Some(restore_size);
        });
        toplevel.send_configure();

        start_window_transition(
            window,
            Rectangle::new(current_loc, current_size),
            Rectangle::new(restore_loc, restore_size),
        );
    }
    pub(crate) fn toggle_fullscreen(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else {
            return;
        };
        let is_fullscreen = toplevel
            .current_state()
            .states
            .contains(xdg_toplevel::State::Fullscreen);
        if is_fullscreen {
            self.unfullscreen_window(window);
        } else {
            self.fullscreen_window(window, None);
        }
    }
}

impl BabydraState {
    pub(crate) fn maximize_window(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else {
            return;
        };

        self.unminimize_window(window);

        let current_loc = self
            .windows
            .space
            .element_location(window)
            .unwrap_or_else(default_smithay_position);
        let current_size = window.geometry().size;

        {
            let mut state_guard = lock_window_state(window);
            if state_guard.saved_location.is_none() {
                state_guard.saved_location = Some(current_loc);
                state_guard.saved_size = Some(current_size);
            }
        }

        let output = self
            .windows
            .space
            .outputs_for_element(window)
            .into_iter()
            .next()
            .or_else(|| self.windows.space.outputs().next().cloned());
        let Some(output) = output else {
            return;
        };
        let Some(output_geometry) = self.windows.space.output_geometry(&output) else {
            return;
        };

        let layer_map = smithay::desktop::layer_map_for_output(&output);
        let non_exclusive = layer_map.non_exclusive_zone();

        let target = to_smithay_rect(maximize_target(
            to_pure_rect(output_geometry),
            to_pure_rect(non_exclusive),
        ));
        let target_loc = target.loc;
        let target_size = target.size;

        self.windows
            .space
            .map_element(window.clone(), target_loc, true);
        self.windows.space.raise_element(window, true);
        self.raise_window(window);
        self.windows.space.refresh();

        toplevel.with_pending_state(|state| {
            state.states.set(xdg_toplevel::State::Maximized);
            state.size = Some(target_size);
        });
        toplevel.send_configure();

        start_window_transition(
            window,
            Rectangle::new(current_loc, current_size),
            Rectangle::new(target_loc, target_size),
        );
    }
    pub(crate) fn unmaximize_window(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else {
            return;
        };

        let current_loc = self
            .windows
            .space
            .element_location(window)
            .unwrap_or_else(default_smithay_position);
        let current_size = window.geometry().size;

        let (saved_loc, saved_size) = {
            let mut state_guard = lock_window_state(window);
            (
                state_guard.saved_location.take(),
                state_guard.saved_size.take(),
            )
        };

        let (restore_loc, restore_size) =
            smithay_restore_target(saved_loc.zip(saved_size), current_size);
        self.windows
            .space
            .map_element(window.clone(), restore_loc, false);

        toplevel.with_pending_state(|state| {
            state.states.unset(xdg_toplevel::State::Maximized);
            state.size = Some(restore_size);
        });
        toplevel.send_configure();

        start_window_transition(
            window,
            Rectangle::new(current_loc, current_size),
            Rectangle::new(restore_loc, restore_size),
        );
    }
    pub(crate) fn toggle_maximize(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else {
            return;
        };
        let is_maximized = toplevel
            .current_state()
            .states
            .contains(xdg_toplevel::State::Maximized);
        if is_maximized {
            self.unmaximize_window(window);
        } else {
            self.maximize_window(window);
        }
    }
}

impl BabydraState {
    pub(crate) fn minimize_window(&mut self, window: &Window) {
        let current_loc = self.windows.space.element_location(window);
        {
            let mut state_guard = lock_window_state(window);
            state_guard.is_minimized = true;
            if let Some(loc) = current_loc {
                state_guard.saved_location = Some(loc);
            }
        }

        start_window_minimizing(window);

        let next_top = self
            .windows
            .space
            .elements()
            .rev()
            .find(|w| *w != window && !is_window_exiting(w))
            .cloned();
        match next_top.as_ref() {
            Some(next) => {
                next.set_activated(true);
                if let Some(top) = next.toplevel() {
                    if let Some(keyboard) = self.wayland.seat().get_keyboard() {
                        keyboard.set_focus(
                            self,
                            Some(top.wl_surface().clone()),
                            SERIAL_COUNTER.next_serial(),
                        );
                    }
                    top.send_configure();
                }
            }
            None => {
                if let Some(keyboard) = self.wayland.seat().get_keyboard() {
                    keyboard.set_focus(
                        self,
                        Option::<WlSurface>::None,
                        SERIAL_COUNTER.next_serial(),
                    );
                }
            }
        }

        self.windows.space.elements().for_each(|w| {
            if next_top.as_ref() != Some(w) {
                w.set_activated(false);
            }
            if let Some(top) = w.toplevel() {
                top.send_pending_configure();
            }
        });
        self.update_active_window(next_top.as_ref());
    }

    pub(crate) fn show_desktop(&mut self) -> bool {
        if !self.show_desktop_minimized.is_empty() {
            let windows = std::mem::take(&mut self.show_desktop_minimized);
            for window in &windows {
                self.unminimize_window(window);
            }
            return true;
        }

        let windows: Vec<Window> = self
            .windows
            .space
            .elements()
            .filter(|window| !is_window_exiting(window) && !lock_window_state(window).is_minimized)
            .cloned()
            .collect();
        if windows.is_empty() {
            return false;
        }
        for window in &windows {
            self.minimize_window(window);
        }
        self.show_desktop_minimized = windows;
        true
    }

    pub(crate) fn unminimize_window(&mut self, window: &Window) {
        let was_minimized = {
            let mut state_guard = lock_window_state(window);
            let was = state_guard.is_minimized;
            state_guard.is_minimized = false;
            was
        };

        if was_minimized || !self.windows.space.elements().any(|w| w == window) {
            let loc = {
                let state_guard = lock_window_state(window);
                state_guard
                    .saved_location
                    .unwrap_or_else(default_smithay_position)
            };
            cancel_minimizing_animation(window);
            self.windows.space.map_element(window.clone(), loc, true);
        }

        if was_minimized {
            start_window_restoring(window);
        }

        self.windows.space.raise_element(window, true);
        self.raise_window(window);
        self.windows.space.refresh();

        self.windows.space.elements().for_each(|w| {
            let active = w == window;
            w.set_activated(active);
            if let Some(toplevel) = w.toplevel() {
                toplevel.send_pending_configure();
            }
        });

        if let Some(toplevel) = window.toplevel() {
            if let Some(keyboard) = self.wayland.seat().get_keyboard() {
                keyboard.set_focus(
                    self,
                    Some(toplevel.wl_surface().clone()),
                    SERIAL_COUNTER.next_serial(),
                );
            }
            toplevel.send_configure();
        }
        self.update_active_window(Some(window));
    }
}
