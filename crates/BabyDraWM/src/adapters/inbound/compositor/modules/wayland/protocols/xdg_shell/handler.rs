use super::window_ops;
use crate::adapters::inbound::compositor::app::state::BabydraState;
use crate::adapters::inbound::compositor::modules::window::metadata;
use smithay::{
    delegate_xdg_shell,
    desktop::{PopupKind, Window},
    reexports::wayland_server::protocol::wl_seat,
    utils::{Serial, SERIAL_COUNTER},
    wayland::shell::xdg::{
        PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
    },
};

fn is_picture_in_picture(window: &Window) -> bool {
    metadata::get(window).is_some_and(|metadata| metadata.is_picture_in_picture())
}

fn refresh_window_metadata(state: &mut BabydraState, surface: &ToplevelSurface) {
    let window = Window::new_wayland_window(surface.clone());
    metadata::refresh(&window);
    if let Some(active) = state.active_window() {
        if active.toplevel() == Some(surface) {
            state.update_active_window(Some(&active));
        }
    }

    if is_picture_in_picture(&window)
        && state
            .active_window()
            .is_some_and(|active| active.toplevel() == Some(surface))
    {
        let replacement = state
            .windows
            .space
            .elements()
            .rev()
            .find(|candidate| **candidate != window && !is_picture_in_picture(candidate))
            .cloned();
        if let Some(keyboard) = state.wayland.seat().get_keyboard() {
            let target_surface = replacement
                .as_ref()
                .and_then(|target| target.toplevel().map(|t| t.wl_surface().clone()));
            keyboard.set_focus(state, target_surface, SERIAL_COUNTER.next_serial());
        }
        state.update_active_window(replacement.as_ref());
    }
}

impl XdgShellHandler for BabydraState {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.wayland.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        let window = Window::new_wayland_window(surface.clone());
        metadata::refresh(&window);
        let pip = is_picture_in_picture(&window);
        let count = self.windows.space.elements().count() as i32;
        let offset = (count * 36) % 288;
        let loc = (48 + offset, 48 + offset);
        self.windows.space.map_element(window.clone(), loc, !pip);
        self.cleanup_windows();
        self.windows.push(window.clone());
        if !pip {
            if let Some(keyboard) = self.wayland.seat().get_keyboard() {
                keyboard.set_focus(
                    self,
                    Some(surface.wl_surface().clone()),
                    SERIAL_COUNTER.next_serial(),
                );
            }
        }
        surface.send_configure();
        self.windows.space.elements().for_each(|w| {
            if let Some(toplevel) = w.toplevel() {
                toplevel.send_pending_configure();
            }
        });
        if !pip {
            self.update_active_window(Some(&window));
        }
        self.restack_always_on_top_windows();
    }

    fn parent_changed(&mut self, surface: ToplevelSurface) {
        refresh_window_metadata(self, &surface);
        self.restack_always_on_top_windows();
    }

    fn title_changed(&mut self, surface: ToplevelSurface) {
        refresh_window_metadata(self, &surface);
    }

    fn app_id_changed(&mut self, surface: ToplevelSurface) {
        refresh_window_metadata(self, &surface);
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        let _ = self.resources.popups.track_popup(PopupKind::Xdg(surface));
    }

    fn grab(&mut self, _surface: PopupSurface, _seat: wl_seat::WlSeat, _serial: Serial) {}

    fn move_request(&mut self, surface: ToplevelSurface, _seat: wl_seat::WlSeat, _serial: Serial) {
        window_ops::move_request(self, &surface);
    }

    fn resize_request(
        &mut self,
        surface: ToplevelSurface,
        _seat: wl_seat::WlSeat,
        _serial: Serial,
        edges: smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge,
    ) {
        window_ops::resize_request(self, &surface, edges);
    }

    fn maximize_request(&mut self, surface: ToplevelSurface) {
        window_ops::maximize_request(self, &surface);
    }

    fn unmaximize_request(&mut self, surface: ToplevelSurface) {
        window_ops::unmaximize_request(self, &surface);
    }

    fn minimize_request(&mut self, surface: ToplevelSurface) {
        window_ops::minimize_request(self, &surface);
    }

    fn fullscreen_request(
        &mut self,
        surface: ToplevelSurface,
        output: Option<smithay::reexports::wayland_server::protocol::wl_output::WlOutput>,
    ) {
        window_ops::fullscreen_request(self, &surface, output);
    }

    fn unfullscreen_request(&mut self, surface: ToplevelSurface) {
        window_ops::unfullscreen_request(self, &surface);
    }

    fn reposition_request(
        &mut self,
        surface: PopupSurface,
        positioner: PositionerState,
        token: u32,
    ) {
        surface.with_pending_state(|state| {
            state.geometry = positioner.get_geometry();
            state.positioner = positioner;
        });
        surface.send_repositioned(token);
    }
}

delegate_xdg_shell!(BabydraState);
