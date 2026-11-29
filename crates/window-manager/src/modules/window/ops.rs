pub(crate) use crate::modules::window::animation::{
    cancel_minimizing_animation, is_window_exiting, start_window_minimizing, start_window_opening,
    start_window_restoring, start_window_transition, window_animation_frame,
};

#[expect(
    clippy::module_inception,
    reason = "historical module name kept for path compatibility"
)]
pub(crate) mod ops {

    use crate::protocol::{ActiveWindowInfo, Event};
    use smithay::{
        desktop::Window, reexports::wayland_server::Resource, utils::IsAlive,
        wayland::shell::xdg::ToplevelSurface,
    };

    use crate::{app::state::BabydraState, modules::window::windows::WindowAction};

    impl BabydraState {
        pub(crate) fn cleanup_windows(&mut self) {
            let before = self.windows.len();
            for window in self
                .windows
                .iter()
                .filter(|w| !w.alive())
                .cloned()
                .collect::<Vec<_>>()
            {
                crate::modules::window::metadata::remove(&window);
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
        fn active_window_info(&self, window: Option<&Window>) -> ActiveWindowInfo {
            let Some(window) = window else {
                return ActiveWindowInfo::default();
            };
            let Some(toplevel) = window.toplevel() else {
                return ActiveWindowInfo::default();
            };
            let metadata = crate::modules::window::metadata::get(window).unwrap_or_default();
            let process_id = self
                .wayland
                .display_handle
                .get_client(toplevel.wl_surface().id())
                .ok()
                .and_then(|client| client.get_credentials(&self.wayland.display_handle).ok())
                .and_then(|credentials| u32::try_from(credentials.pid).ok())
                .filter(|pid| *pid > 0);
            ActiveWindowInfo {
                app_id: metadata.app_id,
                title: metadata.title,
                process_id,
            }
        }

        pub(crate) fn update_active_window(&self, window: Option<&Window>) {
            let info = self.active_window_info(window);
            let _ = self.bus.publish_retained(
                "window.active",
                &Event::ActiveWindowChanged { info },
                std::time::Duration::from_secs(60),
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
}
