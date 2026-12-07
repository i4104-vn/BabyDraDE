use gtk4::prelude::*;
use services::i18n::trans;
use services::system::certificates::{
    install_ca_certificate, list_ca_certificates, remove_ca_certificate,
};
use std::path::PathBuf;

fn build_cert_card(
    name: &str,
    path: PathBuf,
    on_reload: impl Fn() + Clone + 'static,
) -> gtk4::Overlay {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    card.add_css_class("settings-card");
    card.add_css_class("device-card");
    card.add_css_class("cert-card");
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

    let del_btn = gtk4::Button::new();
    del_btn.add_css_class("icon-btn");
    del_btn.add_css_class("circular");
    del_btn.add_css_class("delete-btn");
    del_btn.set_valign(gtk4::Align::Center);
    del_btn.set_cursor_from_name(Some("pointer"));
    del_btn.set_tooltip_text(Some(&trans("settings.cert_delete")));
    let del_icon = ui_kit::get_icon("edit-delete", 16);
    del_icon.set_pixel_size(16);
    del_btn.set_child(Some(&del_icon));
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

    del_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        let path_c = path.clone();
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        let _ = common::threading::spawn_named("babydra-cert-remove", move || {
            let _ = tx.send(remove_ca_certificate(&path_c));
        });
        let btn_c = btn.clone();
        let reload_c = on_reload.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
            if let Ok(res) = rx.try_recv() {
                btn_c.set_sensitive(true);
                if let Err(err) = res {
                    tracing::warn!("failed to remove certificate: {err}");
                }
                reload_c();
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    });

    ui_kit::components::wrap_with_spotlight(&card, 16.0)
}

fn reload_certs(flow: &gtk4::FlowBox, stack: &gtk4::Stack) {
    while let Some(child) = flow.first_child() {
        flow.remove(&child);
    }

    let certs = list_ca_certificates();
    if certs.is_empty() {
        stack.set_visible_child_name("empty");
        return;
    }
    stack.set_visible_child_name("cards");

    let flow_c = flow.clone();
    let stack_c = stack.clone();
    let reload_fn = move || reload_certs(&flow_c, &stack_c);

    for cert in certs {
        let card = build_cert_card(&cert.name, cert.path, reload_fn.clone());
        flow.insert(&card, -1);
    }
}

pub(crate) fn build_certificates() -> gtk4::Widget {
    let container = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    container.set_vexpand(true);
    container.set_valign(gtk4::Align::Fill);

    let header_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_box.set_margin_bottom(4);

    let title_lbl = gtk4::Label::new(Some(&trans("settings.cert_title")));
    title_lbl.add_css_class("settings-page-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_hexpand(true);
    header_box.append(&title_lbl);

    let add_btn = gtk4::Button::new();
    add_btn.add_css_class("icon-btn");
    add_btn.add_css_class("circular");
    add_btn.set_cursor_from_name(Some("pointer"));
    add_btn.set_valign(gtk4::Align::Center);
    add_btn.set_size_request(34, 34);
    let add_icon = ui_kit::get_icon("plus", 16);
    add_icon.set_pixel_size(16);
    add_btn.set_child(Some(&add_icon));
    add_btn.set_tooltip_text(Some(&trans("settings.cert_add_btn")));
    header_box.append(&add_btn);
    container.append(&header_box);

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

    let empty_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    empty_box.set_valign(gtk4::Align::Center);
    empty_box.set_halign(gtk4::Align::Center);
    empty_box.set_vexpand(true);
    let empty_lbl = gtk4::Label::new(Some(&trans("settings.cert_no_items")));
    empty_lbl.add_css_class("settings-row-desc");
    empty_box.append(&empty_lbl);
    stack.add_named(&empty_box, Some("empty"));

    container.append(&stack);
    reload_certs(&flow, &stack);

    let flow_c = flow.clone();
    let stack_c = stack.clone();
    add_btn.connect_clicked(move |btn| {
        let filter = gtk4::FileFilter::new();
        filter.set_name(Some("CA Certificates (*.crt, *.pem, *.cer)"));
        filter.add_pattern("*.crt");
        filter.add_pattern("*.pem");
        filter.add_pattern("*.cer");

        let parent_win = btn.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
        #[allow(deprecated)]
        let dialog = gtk4::FileChooserNative::new(
            Some(&trans("settings.cert_add_btn")),
            parent_win.as_ref(),
            gtk4::FileChooserAction::Open,
            Some("Add"),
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
                    let _ = common::threading::spawn_named("babydra-cert-install", move || {
                        let _ = tx.send(install_ca_certificate(&path));
                    });
                    let flow_r = flow_in.clone();
                    let stack_r = stack_in.clone();
                    glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
                        if let Ok(install_res) = rx.try_recv() {
                            if let Err(err) = install_res {
                                tracing::warn!("failed to install certificate: {err}");
                            }
                            reload_certs(&flow_r, &stack_r);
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

    container.upcast()
}
