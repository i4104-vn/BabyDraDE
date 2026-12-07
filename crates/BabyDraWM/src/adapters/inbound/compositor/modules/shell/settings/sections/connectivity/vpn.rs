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

    let del_btn = gtk4::Button::new();
    del_btn.add_css_class("icon-btn");
    del_btn.add_css_class("circular");
    del_btn.add_css_class("delete-btn");
    del_btn.set_valign(gtk4::Align::Center);
    del_btn.set_cursor_from_name(Some("pointer"));
    del_btn.set_child(Some(&ui_kit::get_icon("edit-delete", 15)));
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
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        let _ = common::threading::spawn_named("babydra-vpn-toggle", move || {
            let _ = tx.send(set_vpn_active(&uuid_c, active));
        });
        let reload_c = reload_t.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(60), move || {
            if rx.try_recv().is_ok() {
                reload_c();
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
        glib::Propagation::Proceed
    });

    let uuid_d = conn.uuid.clone();
    let reload_d = on_reload;
    del_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        let uuid_c = uuid_d.clone();
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        let _ = common::threading::spawn_named("babydra-vpn-delete", move || {
            let _ = tx.send(delete_vpn(&uuid_c));
        });
        let reload_c = reload_d.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(60), move || {
            if rx.try_recv().is_ok() {
                reload_c();
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    });

    ui_kit::components::wrap_with_spotlight(&card, 16.0)
}

fn reload_vpn_list(flow: &gtk4::FlowBox, stack: &gtk4::Stack) {
    let (tx, rx) = std::sync::mpsc::channel::<Vec<VpnConnection>>();
    let _ = common::threading::spawn_named("babydra-vpn-list", move || {
        let _ = tx.send(list_vpn_connections());
    });

    let flow_c = flow.clone();
    let stack_c = stack.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
        let Ok(conns) = rx.try_recv() else {
            return glib::ControlFlow::Continue;
        };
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
        glib::ControlFlow::Break
    });
}

pub(crate) fn build_vpn() -> gtk4::Widget {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    main_box.set_vexpand(true);
    main_box.set_valign(gtk4::Align::Fill);

    let header_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_row.set_margin_bottom(4);

    let title_lbl = gtk4::Label::new(Some(&trans("settings.vpn_title")));
    title_lbl.add_css_class("settings-page-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_hexpand(true);
    header_row.append(&title_lbl);

    let add_btn = gtk4::Button::new();
    add_btn.add_css_class("icon-btn");
    add_btn.add_css_class("circular");
    add_btn.set_cursor_from_name(Some("pointer"));
    add_btn.set_valign(gtk4::Align::Center);
    add_btn.set_size_request(34, 34);
    add_btn.set_child(Some(&ui_kit::get_icon("plus", 16)));
    add_btn.set_tooltip_text(Some(&trans("settings.vpn_add_profile")));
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
        let filter = gtk4::FileFilter::new();
        filter.set_name(Some(&trans("settings.vpn_filter")));
        filter.add_pattern("*.ovpn");
        filter.add_pattern("*.conf");

        let parent_win = btn.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
        #[allow(deprecated)]
        let dialog = gtk4::FileChooserNative::new(
            Some(&trans("settings.vpn_add_profile")),
            parent_win.as_ref(),
            gtk4::FileChooserAction::Open,
            Some("Import"),
            Some("Cancel"),
        );
        #[allow(deprecated)]
        dialog.add_filter(&filter);

        let flow_in = flow_c.clone();
        let stack_in = stack_c.clone();
        #[allow(deprecated)]
        dialog.connect_response(move |dlg, resp| {
            if resp == gtk4::ResponseType::Accept {
                if let Some(path) = dlg.file().and_then(|f| f.path()) {
                    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
                    let _ = common::threading::spawn_named("babydra-vpn-import", move || {
                        let _ = tx.send(import_vpn_profile(&path));
                    });
                    let flow_r = flow_in.clone();
                    let stack_r = stack_in.clone();
                    glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
                        if let Ok(res) = rx.try_recv() {
                            if let Err(err) = res {
                                tracing::warn!("failed to import VPN profile: {err}");
                            }
                            reload_vpn_list(&flow_r, &stack_r);
                            glib::ControlFlow::Break
                        } else {
                            glib::ControlFlow::Continue
                        }
                    });
                }
            }
            dlg.destroy();
        });
        #[allow(deprecated)]
        dialog.show();
    });

    main_box.upcast()
}
