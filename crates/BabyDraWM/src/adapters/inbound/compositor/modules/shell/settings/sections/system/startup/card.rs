use gtk4::prelude::*;
use services::i18n::trans;

fn extract_command_title(cmd: &str) -> String {
    let clean = cmd.trim();
    if clean.is_empty() {
        return "Command".to_string();
    }
    if let Some(rest) = clean.strip_prefix("export ") {
        if let Some((var, _)) = rest.split_once('=') {
            return format!("export {}", var.trim());
        }
        return "export".to_string();
    }
    let first_token = clean.split_whitespace().next().unwrap_or(clean);
    let bin_name = first_token
        .rsplit('/')
        .next()
        .unwrap_or(first_token)
        .trim_end_matches('&')
        .trim();
    if bin_name.is_empty() {
        clean.to_string()
    } else {
        bin_name.to_string()
    }
}

fn is_shell_command(cmd: &str) -> bool {
    let lower = cmd.trim().to_lowercase();
    lower.starts_with("export ")
        || lower.starts_with("dbus")
        || lower.contains("systemd")
        || lower.starts_with("sh ")
        || lower.starts_with("bash ")
        || lower.contains(".sh")
        || lower.contains("babydra-switcher")
        || lower.contains("babydrade")
        || lower.contains("babydra-desktop-environment")
        || lower.contains("babydra-settings")
}

pub(super) fn build_startup_card(
    index: usize,
    cmd: &str,
    on_edit: impl Fn(usize, String) + 'static,
    on_delete: impl Fn(usize) + 'static,
) -> gtk4::Overlay {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    card.add_css_class("settings-card");
    card.add_css_class("device-card");
    card.add_css_class("startup-card");
    card.set_hexpand(true);
    card.set_halign(gtk4::Align::Fill);
    card.set_size_request(-1, 130);

    let top_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    top_row.set_valign(gtk4::Align::Center);

    let icon_badge = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    icon_badge.add_css_class("blue-icon-badge-sm");
    icon_badge.set_valign(gtk4::Align::Center);
    icon_badge.set_halign(gtk4::Align::Start);

    let icon_widget: gtk4::Widget = if cmd.contains("babydra") || cmd.contains("fcitx") {
        let logo = ui_kit::get_logo_png(18);
        logo.set_valign(gtk4::Align::Center);
        logo.set_halign(gtk4::Align::Center);
        logo.set_vexpand(true);
        logo.upcast()
    } else {
        let icon = ui_kit::get_icon("folder-documents", 16);
        icon.set_pixel_size(16);
        icon.set_valign(gtk4::Align::Center);
        icon.set_halign(gtk4::Align::Center);
        icon.set_vexpand(true);
        icon.upcast()
    };
    icon_badge.append(&icon_widget);
    top_row.append(&icon_badge);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    top_row.append(&spacer);

    let actions_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    actions_box.set_valign(gtk4::Align::Center);

    let edit_btn = gtk4::Button::new();
    edit_btn.add_css_class("icon-btn");
    edit_btn.add_css_class("circular");
    edit_btn.set_valign(gtk4::Align::Center);
    edit_btn.set_cursor_from_name(Some("pointer"));
    edit_btn.set_tooltip_text(Some(&trans("settings.startup_edit")));
    let edit_icon = ui_kit::get_icon("edit", 15);
    edit_icon.set_pixel_size(15);
    edit_btn.set_child(Some(&edit_icon));

    let del_btn = gtk4::Button::new();
    del_btn.add_css_class("icon-btn");
    del_btn.add_css_class("circular");
    del_btn.add_css_class("delete-btn");
    del_btn.set_valign(gtk4::Align::Center);
    del_btn.set_cursor_from_name(Some("pointer"));
    del_btn.set_tooltip_text(Some(&trans("settings.startup_remove")));
    let del_icon = ui_kit::get_icon("edit-delete", 15);
    del_icon.set_pixel_size(15);
    del_btn.set_child(Some(&del_icon));

    actions_box.append(&edit_btn);
    actions_box.append(&del_btn);
    top_row.append(&actions_box);
    card.append(&top_row);

    let mid_spacer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    mid_spacer.set_vexpand(true);
    card.append(&mid_spacer);

    let title_lbl = gtk4::Label::new(Some(&extract_command_title(cmd)));
    title_lbl.add_css_class("settings-row-title");
    title_lbl.set_xalign(0.0);
    title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    card.append(&title_lbl);

    let bottom_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let cmd_lbl = gtk4::Label::new(Some(cmd));
    cmd_lbl.add_css_class("settings-row-desc");
    cmd_lbl.set_xalign(0.0);
    cmd_lbl.set_hexpand(true);
    cmd_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    bottom_row.append(&cmd_lbl);

    let is_cmd = is_shell_command(cmd);
    let badge_text = if is_cmd {
        trans("settings.startup_badge_cmd")
    } else {
        trans("settings.startup_badge_app")
    };
    let badge = gtk4::Label::new(Some(&badge_text));
    if is_cmd {
        badge.add_css_class("startup-badge-cmd");
    } else {
        badge.add_css_class("battery-badge-charging");
    }
    badge.set_valign(gtk4::Align::Center);
    bottom_row.append(&badge);
    card.append(&bottom_row);

    let cmd_owned = cmd.to_string();
    edit_btn.connect_clicked(move |_| on_edit(index, cmd_owned.clone()));
    del_btn.connect_clicked(move |_| on_delete(index));

    ui_kit::components::wrap_with_spotlight(&card, 16.0)
}
