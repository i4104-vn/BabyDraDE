
use smithay::desktop::{layer_map_for_output, PopupManager, Window};

use crate::modules::input::InputContext;

use crate::modules::input::pointer::button::ButtonContext;

pub(super) fn raise_and_focus<C: InputContext>(ctx: &mut ButtonContext<'_, C>, window: &Window) {
    ctx.state.space_mut().raise_element(window, true);
    ctx.state.raise_window(window);
    if let Some(toplevel) = window.toplevel() {
        ctx.state
            .set_keyboard_focus(Some(toplevel.wl_surface().clone()), ctx.serial);
    }
    ctx.state.space().elements().for_each(|w| {
        let active = w == window;
        w.set_activated(active);
        if let Some(top) = w.toplevel() {
            top.send_pending_configure();
        }
    });
}

pub(super) fn dismiss_popups<C: InputContext>(ctx: &mut ButtonContext<'_, C>) {
    for output in ctx.state.space().outputs() {
        let layer_map = layer_map_for_output(output);
        for layer in layer_map.layers() {
            let surface = layer.wl_surface();
            for (popup, _) in PopupManager::popups_for_surface(surface) {
                let _ = PopupManager::dismiss_popup(surface, &popup);
            }
        }
    }
}
