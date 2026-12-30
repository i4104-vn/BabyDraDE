use super::vpn_card::build_vpn_card;
use crate::adapters::inbound::tools::settings::ui;
use crate::application::ports::VpnPort;
use gtk4::prelude::*;
use services::i18n::trans;
use std::sync::Arc;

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
