use super::{popover, render};
use crate::adapters::inbound::topbar::control::control_center::{
    close_all_panels, create_cc_window, WindowSlot,
};
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::TopbarPreload;
use gtk4::prelude::*;
use popover::{setup_status_popover, StatusPopoverContext};
use std::sync::Arc;

pub(crate) struct StatusSection {
    pub(crate) widget: gtk4::Box,
}

pub(crate) fn create_status_icons(
    app: &gtk4::Application,
    cc_slot: WindowSlot,
    preload: &TopbarPreload,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) -> StatusSection {
    let (status_box, status_button, separator, vol_icon, net_container, vpn_icon, bat_widget) =
        render::build_status_row(preload, reader.clone());
    let popovers = setup_status_popover(StatusPopoverContext {
        volume_icon: &vol_icon,
        network_container: &net_container,
        vpn_icon: &vpn_icon,
        battery: &bat_widget,
        reader: reader.clone(),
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
        let new_win = create_cc_window(
            &app_c,
            cc_inner.clone(),
            vol_icon_c.clone(),
            reader.clone(),
            commands.clone(),
        );
        *cc_inner.borrow_mut() = Some(new_win);
    });
    status_box.append(&status_button);
    status_box.append(&separator);
    StatusSection { widget: status_box }
}
