use crate::adapters::inbound::tools::settings::ui;
use crate::application::ports::{VpnConnection, VpnPort};
use gtk4::prelude::*;
use services::i18n::trans;
use std::sync::Arc;

fn build_vpn_card(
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

fn reload_vpn_list(flow: &gtk4::FlowBox, stack: &gtk4::Stack, vpn: Arc<dyn VpnPort>) {
    let flow_c = flow.clone();
    let stack_c = stack.clone();
    let vpn_cb = Arc::clone(&vpn);
    ui::spawn_and_poll(
        "babydra-vpn-list",
        move || vpn.list(),
        std::time::Duration::from_millis(50),
        move |conns| {
            while let Some(child) = flow_c.first_child() {
                flow_c.remove(&child);
            }
            if conns.is_empty() {
                stack_c.set_visible_child_name("empty");
            } else {
                stack_c.set_visible_child_name("cards");
                let flow_in = flow_c.clone();
                let stack_in = stack_c.clone();
                let vpn_reload = Arc::clone(&vpn_cb);
                let reload_cb =
                    move || reload_vpn_list(&flow_in, &stack_in, Arc::clone(&vpn_reload));
                for conn in conns {
                    flow_c.insert(
                        &build_vpn_card(&conn, reload_cb.clone(), Arc::clone(&vpn_cb)),
                        -1,
                    );
                }
            }
        },
    );
}

pub(crate) fn build_vpn(vpn: Arc<dyn VpnPort>) -> gtk4::Widget {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    main_box.set_vexpand(true);
    main_box.set_valign(gtk4::Align::Fill);

    let header_row = ui::page_header(&trans("settings.vpn_title"));
    let add_btn = ui::icon_button("plus", &trans("settings.vpn_add_profile"), 16, None);
    add_btn.set_size_request(34, 34);
    header_row.append(&add_btn);
    main_box.append(&header_row);

    let stack = gtk4::Stack::new();
    stack.set_vexpand(true);
    stack.set_hexpand(true);
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);

    let flow = ui::card_grid(1, 3);
    let scroll = ui::scroll_view(&flow);
    stack.add_named(&scroll, Some("cards"));

    let loading_lbl = gtk4::Label::new(Some("Loading VPN connections..."));
    loading_lbl.add_css_class("settings-row-desc");
    loading_lbl.set_valign(gtk4::Align::Center);
    stack.add_named(&loading_lbl, Some("loading"));

    let empty_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    empty_box.set_valign(gtk4::Align::Center);
    empty_box.set_halign(gtk4::Align::Center);
    let empty_title = gtk4::Label::new(Some(&trans("settings.vpn_no_profiles")));
    empty_title.add_css_class("settings-row-title");
    let empty_sub = gtk4::Label::new(Some(&trans("settings.vpn_no_profiles_sub")));
    empty_sub.add_css_class("settings-row-desc");
    empty_box.append(&empty_title);
    empty_box.append(&empty_sub);
    stack.add_named(&empty_box, Some("empty"));

    stack.set_visible_child_name("loading");
    main_box.append(&stack);

    reload_vpn_list(&flow, &stack, Arc::clone(&vpn));

    let flow_c = flow.clone();
    let stack_c = stack.clone();
    add_btn.connect_clicked(move |btn| {
        let flow_in = flow_c.clone();
        let stack_in = stack_c.clone();
        let vpn_pick = Arc::clone(&vpn);
        ui::pick_file(
            btn,
            &trans("settings.vpn_add_profile"),
            &trans("settings.vpn_filter"),
            ["*.ovpn", "*.conf"],
            "Import",
            move |path| {
                let vpn_work = Arc::clone(&vpn_pick);
                let vpn_reload = Arc::clone(&vpn_pick);
                ui::spawn_and_poll(
                    "babydra-vpn-import",
                    move || vpn_work.import(&path),
                    std::time::Duration::from_millis(50),
                    move |res| {
                        if let Err(err) = res {
                            tracing::warn!("failed to import VPN profile: {err}");
                        }
                        reload_vpn_list(&flow_in, &stack_in, vpn_reload);
                    },
                );
            },
        );
    });

    main_box.upcast()
}
