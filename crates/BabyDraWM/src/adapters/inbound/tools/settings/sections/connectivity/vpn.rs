use crate::adapters::inbound::tools::settings::ui;
use gtk4::prelude::*;
use services::i18n::trans;
use services::system::vpn::{
    delete_vpn, import_vpn_profile, list_vpn_connections, set_vpn_active, VpnConnection,
};

fn build_vpn_card(conn: &VpnConnection, on_reload: impl Fn() + Clone + 'static) -> gtk4::Overlay {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    card.add_css_class("settings-card");
    card.add_css_class("device-card");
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
    toggle.connect_state_set(move |_, active| {
        let uuid_c = uuid_t.clone();
        let reload_c = reload_t.clone();
        ui::spawn_and_poll(
            "babydra-vpn-toggle",
            move || set_vpn_active(&uuid_c, active),
            std::time::Duration::from_millis(60),
            move |_| reload_c(),
        );
        glib::Propagation::Proceed
    });

    let uuid_d = conn.uuid.clone();
    let reload_d = on_reload;
    del_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        let uuid_c = uuid_d.clone();
        let reload_c = reload_d.clone();
        ui::spawn_and_poll(
            "babydra-vpn-delete",
            move || delete_vpn(&uuid_c),
            std::time::Duration::from_millis(60),
            move |_| reload_c(),
        );
    });

    ui_kit::components::wrap_with_spotlight(&card, 16.0)
}

fn reload_vpn_list(flow: &gtk4::FlowBox, stack: &gtk4::Stack) {
    let flow_c = flow.clone();
    let stack_c = stack.clone();
    ui::spawn_and_poll(
        "babydra-vpn-list",
        list_vpn_connections,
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
                let reload_cb = move || reload_vpn_list(&flow_in, &stack_in);
                for conn in conns {
                    flow_c.insert(&build_vpn_card(&conn, reload_cb.clone()), -1);
                }
            }
        },
    );
}

pub(crate) fn build_vpn() -> gtk4::Widget {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    main_box.set_vexpand(true);
    main_box.set_valign(gtk4::Align::Fill);

    let header_row = ui::page_header(&trans("settings.vpn_title"));
    let add_btn = ui::icon_button("plus", &trans("settings.vpn_add_profile"), 16, None);
    header_row.append(&add_btn);
    main_box.append(&header_row);

    let stack = gtk4::Stack::new();
    stack.set_vexpand(true);
    stack.set_hexpand(true);
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);

    let flow = gtk4::FlowBox::new();
    flow.set_valign(gtk4::Align::Start);
    flow.set_min_children_per_line(1);
    flow.set_max_children_per_line(3);
    flow.set_column_spacing(12);
    flow.set_row_spacing(12);
    flow.set_homogeneous(true);
    flow.set_selection_mode(gtk4::SelectionMode::None);

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_child(Some(&flow));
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

    reload_vpn_list(&flow, &stack);

    let flow_c = flow.clone();
    let stack_c = stack.clone();
    add_btn.connect_clicked(move |btn| {
        let flow_in = flow_c.clone();
        let stack_in = stack_c.clone();
        ui::pick_file(
            btn,
            &trans("settings.vpn_add_profile"),
            &trans("settings.vpn_filter"),
            ["*.ovpn", "*.conf"],
            "Import",
            move |path| {
                ui::spawn_and_poll(
                    "babydra-vpn-import",
                    move || import_vpn_profile(&path),
                    std::time::Duration::from_millis(50),
                    move |res| {
                        if let Err(err) = res {
                            tracing::warn!("failed to import VPN profile: {err}");
                        }
                        reload_vpn_list(&flow_in, &stack_in);
                    },
                );
            },
        );
    });

    main_box.upcast()
}
