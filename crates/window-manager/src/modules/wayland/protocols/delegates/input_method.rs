
use smithay::{
    delegate_input_method_manager, delegate_text_input_manager, delegate_virtual_keyboard_manager,
    desktop::{PopupKind, PopupManager},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Rectangle},
    wayland::input_method::{InputMethodHandler, PopupSurface},
};

use crate::app::state::BabydraState;

impl InputMethodHandler for BabydraState {
    fn new_popup(&mut self, surface: PopupSurface) {
        let _ = self.resources.popups.track_popup(PopupKind::from(surface));
    }

    fn dismiss_popup(&mut self, surface: PopupSurface) {
        if let Some(parent) = surface.get_parent().map(|parent| parent.surface.clone()) {
            let _ = PopupManager::dismiss_popup(&parent, &PopupKind::from(surface));
        }
    }

    fn popup_repositioned(&mut self, _surface: PopupSurface) {
    }

    fn parent_geometry(&self, parent: &WlSurface) -> Rectangle<i32, Logical> {
        self.windows
            .space
            .elements()
            .find_map(|window| {
                window
                    .toplevel()
                    .is_some_and(|toplevel| toplevel.wl_surface() == parent)
                    .then(|| window.geometry())
            })
            .unwrap_or_default()
    }
}

delegate_input_method_manager!(BabydraState);
delegate_text_input_manager!(BabydraState);
delegate_virtual_keyboard_manager!(BabydraState);
