use crate::adapters::inbound::tools::settings::ui;
use crate::application::ports::{VpnConnection, VpnPort};
use gtk4::prelude::*;
use std::sync::Arc;

pub(super) fn build_vpn_card(
    conn: &VpnConnection,
    on_reload: impl Fn() + Clone + 'static,
    vpn: Arc<dyn VpnPort>,
) -> gtk4::Overlay {
    let card = ui::card(&["device-card"]);
    card.set_hexpand(true);
    card.set_halign(gtk4::Align::Fill);
    card.set_size_request(-1, 130);

    let top_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    top_row.set_valign(gtk4::Align::Center);

    let icon_badge = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    icon_badge.add_css_class("blue-icon-badge-sm");
    icon_badge.set_valign(gtk4::Align::Center);
    let shield_icon = ui_kit::get_icon("shield", 18);
    shield_icon.set_valign(gtk4::Align::Center);
    shield_icon.set_halign(gtk4::Align::Center);
    shield_icon.set_vexpand(true);
    icon_badge.append(&shield_icon);
    top_row.append(&icon_badge);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    top_row.append(&spacer);

    let toggle = gtk4::Switch::new();
    toggle.set_active(conn.active);
    toggle.set_valign(gtk4::Align::Center);
    toggle.set_cursor_from_name(Some("pointer"));
    top_row.append(&toggle);

    let del_btn = ui::icon_button("edit-delete", "", 15, Some("delete-btn"));
    top_row.append(&del_btn);

    card.append(&top_row);

    let mid_spacer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    mid_spacer.set_vexpand(true);
    card.append(&mid_spacer);

    let name_lbl = gtk4::Label::new(Some(&conn.name));
    name_lbl.add_css_class("settings-row-title");
    name_lbl.set_xalign(0.0);
    name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    card.append(&name_lbl);

    let bottom_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let type_lbl = gtk4::Label::new(Some(&conn.vpn_type.to_uppercase()));
    type_lbl.add_css_class("settings-row-desc");
    type_lbl.set_xalign(0.0);
    type_lbl.set_hexpand(true);
    bottom_row.append(&type_lbl);

    let status_badge = gtk4::Label::new(Some(if conn.active { "Connected" } else { "Off" }));
    if conn.active {
        status_badge.add_css_class("battery-badge-charging");
    } else {
        status_badge.add_css_class("update-count-badge");
    }
    bottom_row.append(&status_badge);
    card.append(&bottom_row);

    let uuid_t = conn.uuid.clone();
    let reload_t = on_reload.clone();
    let vpn_toggle = Arc::clone(&vpn);
    toggle.connect_state_set(move |_, active| {
        let uuid_c = uuid_t.clone();
        let reload_c = reload_t.clone();
        let vpn_t = Arc::clone(&vpn_toggle);
        ui::spawn_and_poll(
            "babydra-vpn-toggle",
            move || {
                let state = if active {
                    common::enums::VpnConnectionState::Active
                } else {
                    common::enums::VpnConnectionState::Inactive
                };
                vpn_t.set_active(&uuid_c, state)
            },
            std::time::Duration::from_millis(60),
            move |_| reload_c(),
        );
        glib::Propagation::Proceed
    });

    let uuid_d = conn.uuid.clone();
    let reload_d = on_reload;
    let vpn_delete = Arc::clone(&vpn);
    del_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        let uuid_c = uuid_d.clone();
        let reload_c = reload_d.clone();
        let vpn_d = Arc::clone(&vpn_delete);
        ui::spawn_and_poll(
            "babydra-vpn-delete",
            move || vpn_d.delete(&uuid_c),
            std::time::Duration::from_millis(60),
            move |_| reload_c(),
        );
    });

    ui_kit::components::wrap_with_spotlight(&card, 16.0)
}
