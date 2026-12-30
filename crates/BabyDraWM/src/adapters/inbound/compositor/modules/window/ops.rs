use crate::adapters::inbound::compositor::app::state::BabydraState;
pub(crate) use crate::adapters::inbound::compositor::modules::window::animation::{
    cancel_minimizing_animation, is_window_exiting, start_window_minimizing, start_window_opening,
    start_window_restoring, start_window_transition, window_animation_frame,
};
use crate::adapters::inbound::compositor::modules::window::metadata;
use crate::adapters::inbound::ipc::{ActiveWindowInfo, Event, WindowAction};
use smithay::{
    desktop::Window, reexports::wayland_server::Resource, utils::IsAlive,
    wayland::shell::xdg::ToplevelSurface,
};
use std::time::Duration;

impl BabydraState {
    pub(crate) fn request_close_all_windows(&self) -> usize {
        let mut closed_windows = 0;

        for window in self.windows.iter().filter(|window| window.alive()) {
            if let Some(toplevel) = window.toplevel() {
                toplevel.send_close();
                closed_windows += 1;
            }
        }

        closed_windows
    }

    pub(crate) fn restack_always_on_top_windows(&mut self) {
        let always_on_top: Vec<Window> = self
            .windows
            .iter()
            .filter(|window| {
                metadata::get(window).is_some_and(|metadata| metadata.is_always_on_top_kind())
            })
            .cloned()
            .collect();
        for window in &always_on_top {
            self.windows.space.raise_element(window, false);
        }
    }

    pub(crate) fn cleanup_windows(&mut self) {
        let before = self.windows.len();
        for window in self
            .windows
            .iter()
            .filter(|w| !w.alive())
            .cloned()
            .collect::<Vec<_>>()
        {
            metadata::remove(&window);
        }
        self.windows.retain(|w| w.alive());

        if self.windows.len() != before || self.windows.is_empty() {
            let active = self.active_window();
            self.update_active_window(active.as_ref());
        }
    }

    pub(crate) fn active_window(&self) -> Option<Window> {
        self.windows.active_window(&self.windows.space)
    }

    pub(crate) fn raise_window(&mut self, window: &Window) {
        self.windows.raise(window);
    }

    pub(crate) fn find_window(&self, surface: &ToplevelSurface) -> Option<Window> {
        self.windows.find_window(surface, &self.windows.space)
    }

    pub(crate) fn active_window_info(&self, window: Option<&Window>) -> ActiveWindowInfo {
        let Some(window) = window else {
            return ActiveWindowInfo::default();
        };
        let Some(toplevel) = window.toplevel() else {
            return ActiveWindowInfo::default();
        };
        let info = metadata::get(window).unwrap_or_default();
        let process_id = self
            .wayland
            .display_handle
            .get_client(toplevel.wl_surface().id())
            .ok()
            .and_then(|client| client.get_credentials(&self.wayland.display_handle).ok())
            .and_then(|credentials| u32::try_from(credentials.pid).ok())
            .filter(|pid| *pid > 0);
        ActiveWindowInfo {
            app_id: info.app_id,
            title: info.title,
            process_id,
        }
    }

    pub(crate) fn update_active_window(&self, window: Option<&Window>) {
        let info = self.active_window_info(window);
        let _ = self.bus.publish_retained(
            "window.active",
            &Event::ActiveWindowChanged { info },
            Duration::from_secs(60),
        );
    }

    pub(crate) fn handle_window_action(&mut self, action: WindowAction) {
        let active = self.active_window();
        let Some(window) = active else {
            return;
        };
        match action {
            WindowAction::Minimize => self.minimize_window(&window),
            WindowAction::Maximize => self.toggle_maximize(&window),
            WindowAction::Fullscreen => self.toggle_fullscreen(&window),
            WindowAction::Close => self.close_window(&window),
        }
    }
}
