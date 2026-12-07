use crate::adapters::inbound::gtk::topbar::control::control_center::{
    close_all_panels, create_cc_window, WindowSlot,
};
use crate::adapters::inbound::gtk::topbar::preload::TopbarPreload;
use gtk4::prelude::*;
use popover::{setup_status_popover, StatusPopoverContext};
pub mod indicators;
pub mod popover;
pub mod render;

pub(super) struct StatusSection {
    pub widget: gtk4::Box,
}

pub(super) fn create_status_icons(
    app: &gtk4::Application,
    cc_slot: WindowSlot,
    preload: &TopbarPreload,
) -> StatusSection {
    let (status_box, status_button, separator, vol_icon, net_container, vpn_icon, bat_widget) =
        render::build_status_row(preload);
    let popovers = setup_status_popover(StatusPopoverContext {
        volume_icon: &vol_icon,
        network_container: &net_container,
        vpn_icon: &vpn_icon,
        battery: &bat_widget,
    });
    let app_c = app.clone();
    let cc_inner = cc_slot.clone();
    let vol_icon_c = vol_icon.clone();
    let popovers_c = popovers;
    status_button.connect_clicked(move |_| {
        popovers_c.popdown_all();
        let was_open = cc_inner.borrow().is_some();
        close_all_panels();
        if was_open {
            return;
        }
        let new_win = create_cc_window(&app_c, cc_inner.clone(), vol_icon_c.clone());
        *cc_inner.borrow_mut() = Some(new_win);
    });
    status_box.append(&status_button);
    status_box.append(&separator);
    StatusSection { widget: status_box }
}
