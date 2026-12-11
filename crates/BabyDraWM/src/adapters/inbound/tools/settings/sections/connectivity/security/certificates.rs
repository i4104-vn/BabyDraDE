use crate::adapters::inbound::tools::settings::ui;
use crate::application::ports::CertificatePort;
use gtk4::prelude::*;
use services::i18n::trans;
use std::path::PathBuf;
use std::sync::Arc;

fn build_cert_card(
    name: &str,
    path: PathBuf,
    on_reload: impl Fn() + Clone + 'static,
    certificates: Arc<dyn CertificatePort>,
) -> gtk4::Overlay {
    let card = ui::card(&["device-card", "cert-card"]);
    card.set_hexpand(true);
    card.set_halign(gtk4::Align::Fill);
    card.set_size_request(-1, 130);

    let top_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    top_row.set_valign(gtk4::Align::Center);

    let icon_badge = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    icon_badge.add_css_class("blue-icon-badge-sm");
    icon_badge.set_valign(gtk4::Align::Center);
    icon_badge.set_halign(gtk4::Align::Start);

    let shield_icon = ui_kit::get_icon("settings", 18);
    shield_icon.set_pixel_size(18);
    shield_icon.set_valign(gtk4::Align::Center);
    shield_icon.set_halign(gtk4::Align::Center);
    shield_icon.set_vexpand(true);
    icon_badge.append(&shield_icon);
    top_row.append(&icon_badge);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    top_row.append(&spacer);

    let del_btn = ui::icon_button(
        "edit-delete",
        &trans("settings.cert_delete"),
        16,
        Some("delete-btn"),
    );
    top_row.append(&del_btn);

    card.append(&top_row);

    let mid_spacer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    mid_spacer.set_vexpand(true);
    card.append(&mid_spacer);

    let name_lbl = gtk4::Label::new(Some(name));
    name_lbl.add_css_class("settings-row-title");
    name_lbl.set_xalign(0.0);
    name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    card.append(&name_lbl);

    let bottom_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let path_str = path.to_string_lossy().to_string();
    let path_lbl = gtk4::Label::new(Some(&path_str));
    path_lbl.add_css_class("settings-row-desc");
    path_lbl.set_xalign(0.0);
    path_lbl.set_hexpand(true);
    path_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    bottom_row.append(&path_lbl);

    let trusted_badge = gtk4::Label::new(Some("Trusted"));
    trusted_badge.add_css_class("battery-badge-charging");
    trusted_badge.set_valign(gtk4::Align::Center);
    bottom_row.append(&trusted_badge);

    card.append(&bottom_row);

    let cert_remove = Arc::clone(&certificates);
    del_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        let path_c = path.clone();
        let btn_c = btn.clone();
        let reload_c = on_reload.clone();
        let certs = Arc::clone(&cert_remove);
        ui::spawn_and_poll(
            "babydra-cert-remove",
            move || certs.remove(&path_c),
            std::time::Duration::from_millis(50),
            move |res| {
                btn_c.set_sensitive(true);
                if let Err(err) = res {
                    tracing::warn!("failed to remove certificate: {err}");
                }
                reload_c();
            },
        );
    });

    ui_kit::components::wrap_with_spotlight(&card, 16.0)
}

fn reload_certs(flow: &gtk4::FlowBox, stack: &gtk4::Stack, certificates: Arc<dyn CertificatePort>) {
    while let Some(child) = flow.first_child() {
        flow.remove(&child);
    }

    let certs = certificates.list();
    if certs.is_empty() {
        stack.set_visible_child_name("empty");
        return;
    }
    stack.set_visible_child_name("cards");

    let flow_c = flow.clone();
    let stack_c = stack.clone();
    let certs_reload = Arc::clone(&certificates);
    let reload_fn = move || reload_certs(&flow_c, &stack_c, Arc::clone(&certs_reload));

    for cert in certs {
        let card = build_cert_card(
            &cert.name,
            cert.path,
            reload_fn.clone(),
            Arc::clone(&certificates),
        );
        flow.insert(&card, -1);
    }
}

pub(crate) fn build_certificates(certificates: Arc<dyn CertificatePort>) -> gtk4::Widget {
    let container = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    container.set_vexpand(true);
    container.set_valign(gtk4::Align::Fill);

    let header_box = ui::page_header(&trans("settings.cert_title"));
    let add_btn = ui::icon_button("plus", &trans("settings.cert_add_btn"), 16, None);
    add_btn.set_size_request(34, 34);
    header_box.append(&add_btn);
    container.append(&header_box);

    let stack = gtk4::Stack::new();
    stack.set_vexpand(true);
    stack.set_hexpand(true);
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);

    let flow = ui::card_grid(1, 3);
    let scroll = ui::scroll_view(&flow);
    stack.add_named(&scroll, Some("cards"));

    let empty_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    empty_box.set_valign(gtk4::Align::Center);
    empty_box.set_halign(gtk4::Align::Center);
    empty_box.set_vexpand(true);
    let empty_lbl = gtk4::Label::new(Some(&trans("settings.cert_no_items")));
    empty_lbl.add_css_class("settings-row-desc");
    empty_box.append(&empty_lbl);
    stack.add_named(&empty_box, Some("empty"));

    container.append(&stack);
    reload_certs(&flow, &stack, Arc::clone(&certificates));

    let flow_c = flow.clone();
    let stack_c = stack.clone();
    add_btn.connect_clicked(move |btn| {
        let flow_in = flow_c.clone();
        let stack_in = stack_c.clone();
        let certs_pick = Arc::clone(&certificates);
        ui::pick_file(
            btn,
            &trans("settings.cert_add_btn"),
            "CA Certificates (*.crt, *.pem, *.cer)",
            ["*.crt", "*.pem", "*.cer"],
            "Add",
            move |path| {
                let certs_work = Arc::clone(&certs_pick);
                let certs_reload = Arc::clone(&certs_pick);
                ui::spawn_and_poll(
                    "babydra-cert-install",
                    move || certs_work.install(&path),
                    std::time::Duration::from_millis(50),
                    move |res| {
                        if let Err(err) = res {
                            tracing::warn!("failed to install certificate: {err}");
                        }
                        reload_certs(&flow_in, &stack_in, certs_reload);
                    },
                );
            },
        );
    });

    container.upcast()
}
