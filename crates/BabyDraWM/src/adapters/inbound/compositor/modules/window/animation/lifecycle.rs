use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::window::models::animation::{
    GeometryTransition, WindowAnimation,
};
use crate::adapters::inbound::compositor::modules::window::state_data::lock_window_state;
use animation::WindowMotion;
use smithay::{
    desktop::Window,
    utils::{Logical, Rectangle, SERIAL_COUNTER},
};

pub(crate) fn is_window_exiting(window: &Window) -> bool {
    let guard = lock_window_state(window);
    matches!(
        guard.animation,
        Some(WindowAnimation::Closing(_)) | Some(WindowAnimation::Minimizing(_))
    )
}

pub(crate) fn start_window_opening(window: &Window) {
    let mut state_guard = lock_window_state(window);
    if !state_guard.has_opened && window.bbox().size.w > 0 && window.bbox().size.h > 0 {
        state_guard.has_opened = true;
        state_guard.animation = Some(WindowAnimation::Opening(WindowMotion::opening()));
    }
}

pub(crate) fn start_window_minimizing(window: &Window) {
    let mut state_guard = lock_window_state(window);
    state_guard.animation = Some(WindowAnimation::Minimizing(WindowMotion::minimizing()));
}

pub(crate) fn cancel_minimizing_animation(window: &Window) {
    let mut state_guard = lock_window_state(window);
    if matches!(state_guard.animation, Some(WindowAnimation::Minimizing(_))) {
        state_guard.animation = None;
    }
}

pub(crate) fn start_window_restoring(window: &Window) {
    let mut state_guard = lock_window_state(window);
    state_guard.animation = Some(WindowAnimation::Restoring(WindowMotion::restoring()));
}

pub(crate) fn start_window_transition(
    window: &Window,
    from: Rectangle<i32, Logical>,
    to: Rectangle<i32, Logical>,
) {
    let mut state_guard = lock_window_state(window);
    if matches!(
        state_guard.animation,
        Some(WindowAnimation::Closing(_)) | Some(WindowAnimation::Minimizing(_))
    ) {
        return;
    }
    state_guard.animation = Some(WindowAnimation::Transition {
        effect: WindowMotion::transition(),
        geometry: GeometryTransition {
            from: from.to_f64(),
            to: to.to_f64(),
        },
    });
}

impl BabydraState {
    pub(crate) fn close_window(&mut self, window: &Window) {
        {
            let mut state_guard = lock_window_state(window);
            if let Some(WindowAnimation::Closing(_)) = state_guard.animation {
                return;
            }
            state_guard.animation = Some(WindowAnimation::Closing(WindowMotion::closing()));
        }

        let next_top = self
            .windows
            .space
            .elements()
            .rev()
            .find(|w| *w != window && !is_window_exiting(w))
            .cloned();
        self.update_active_window(next_top.as_ref());
        if let Some(ref next_win) = next_top {
            if let Some(keyboard) = self.wayland.seat().get_keyboard() {
                if let Some(toplevel) = next_win.toplevel() {
                    keyboard.set_focus(
                        self,
                        Some(toplevel.wl_surface().clone()),
                        SERIAL_COUNTER.next_serial(),
                    );
                }
            }
        }
    }

    pub(crate) fn update_window_animations(&mut self) {
        let switcher_done = self
            .overlays
            .alt_tab_switcher
            .as_ref()
            .is_some_and(|switcher| {
                switcher.closing
                    && !switcher
                        .animation
                        .is_animating_at(std::time::Instant::now())
            });
        if switcher_done {
            self.overlays.alt_tab_switcher = None;
        }
        if let Some(switcher) = self.overlays.alt_tab_switcher.as_mut() {
            switcher.tick_key_repeat();
        }

        let mut to_close = Vec::new();
        let mut finished_opening = Vec::new();
        let mut finished_minimizing = Vec::new();
        let mut finished = Vec::new();

        for window in self.windows.space.elements() {
            let state_guard = lock_window_state(window);
            if let Some(ref anim) = state_guard.animation {
                if !anim.is_animating() {
                    match anim {
                        WindowAnimation::Opening(_) => finished_opening.push(window.clone()),
                        WindowAnimation::Closing(_) => to_close.push(window.clone()),
                        WindowAnimation::Minimizing(_) => finished_minimizing.push(window.clone()),
                        WindowAnimation::Restoring(_) | WindowAnimation::Transition { .. } => {
                            finished.push(window.clone())
                        }
                    }
                }
            }
        }

        for window in finished_opening {
            let mut state_guard = lock_window_state(&window);
            state_guard.animation = None;
        }

        for window in finished {
            let mut state_guard = lock_window_state(&window);
            state_guard.animation = None;
        }

        for window in finished_minimizing {
            {
                let mut state_guard = lock_window_state(&window);
                state_guard.animation = None;
            }
            self.windows.space.unmap_elem(&window);
            self.windows.space.refresh();
        }

        for window in to_close {
            {
                let mut state_guard = lock_window_state(&window);
                state_guard.animation = None;
            }
            if let Some(toplevel) = window.toplevel() {
                toplevel.send_close();
            }
            self.windows.space.unmap_elem(&window);
        }

        self.cleanup_windows();
    }
}
