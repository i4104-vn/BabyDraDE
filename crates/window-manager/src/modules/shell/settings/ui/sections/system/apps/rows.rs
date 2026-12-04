use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use services::i18n::trans;

use super::service::{AppAction, AppItem, PkgItem};

#[derive(Clone)]
pub(super) struct PendingAction {
    pub(super) action: AppAction,
    pub(super) pkg_name: String,
    pub(super) row: gtk4::Box,
    pub(super) parent: gtk4::ListBox,
}

fn clear_list(list: &gtk4::ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

fn placeholder_row(text: &str) -> gtk4::ListBoxRow {
    let row = gtk4::ListBoxRow::new();
    row.set_selectable(false);
    row.set_activatable(false);
    let label = gtk4::Label::new(Some(text));
    label.add_css_class("settings-row-desc");
    label.set_halign(gtk4::Align::Center);
    label.set_valign(gtk4::Align::Center);
    row.set_child(Some(&label));
    row
}

fn action_button(icon: &str, tooltip: &str, kind: &str) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.add_css_class("icon-btn");
    button.add_css_class("circular");
    button.add_css_class(kind);
    button.set_valign(gtk4::Align::Center);
    button.set_cursor_from_name(Some("pointer"));
    button.set_tooltip_text(Some(tooltip));
    let image = ui_kit::get_icon(icon, 16);
    image.set_pixel_size(16);
    button.set_child(Some(&image));
    button
}

fn wire_action_button(
    button: &gtk4::Button,
    action: AppAction,
    pkg_name: &str,
    row: &gtk4::Box,
    list: &gtk4::ListBox,
    pending: &Rc<RefCell<Option<PendingAction>>>,
    on_action: &Rc<dyn Fn(AppAction, String, gtk4::Box, gtk4::ListBox)>,
) {
    let pkg = pkg_name.to_string();
    let row_c = row.clone();
    let list_c = list.clone();
    let pending_c = Rc::clone(pending);
    let action_c = Rc::clone(on_action);
    button.connect_clicked(move |_| {
        *pending_c.borrow_mut() = Some(PendingAction {
            action,
            pkg_name: pkg.clone(),
            row: row_c.clone(),
            parent: list_c.clone(),
        });
        action_c(action, pkg.clone(), row_c.clone(), list_c.clone());
    });
}

fn build_row(
    title: &str,
    subtitle: &str,
    icon_name: Option<&str>,
    can_downgrade: bool,
    pkg_name: &str,
    list: &gtk4::ListBox,
    pending: &Rc<RefCell<Option<PendingAction>>>,
    on_action: &Rc<dyn Fn(AppAction, String, gtk4::Box, gtk4::ListBox)>,
) -> gtk4::ListBoxRow {
    let row_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
    row_box.add_css_class("settings-card-row");
    row_box.set_margin_top(4);
    row_box.set_margin_bottom(4);
    row_box.set_margin_start(8);
    row_box.set_margin_end(8);

    let icon_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    icon_box.add_css_class("blue-icon-badge-sm");
    icon_box.set_valign(gtk4::Align::Center);
    icon_box.set_halign(gtk4::Align::Start);
    let icon = ui_kit::get_fallback_icon(icon_name.unwrap_or_default(), "view-grid");
    icon.set_pixel_size(16);
    icon.set_valign(gtk4::Align::Center);
    icon.set_halign(gtk4::Align::Center);
    icon.set_vexpand(true);
    icon_box.append(&icon);
    row_box.append(&icon_box);

    let text_col = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    text_col.set_hexpand(true);
    text_col.set_valign(gtk4::Align::Center);

    let title_lbl = gtk4::Label::new(Some(title));
    title_lbl.add_css_class("settings-row-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    text_col.append(&title_lbl);

    let sub_lbl = gtk4::Label::new(Some(subtitle));
    sub_lbl.add_css_class("settings-row-desc");
    sub_lbl.set_halign(gtk4::Align::Start);
    sub_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    text_col.append(&sub_lbl);

    row_box.append(&text_col);

    if can_downgrade {
        let downgrade_btn = action_button(
            "folder-download",
            "Downgrade package version",
            "downgrade-btn",
        );
        wire_action_button(
            &downgrade_btn,
            AppAction::Downgrade,
            pkg_name,
            &row_box,
            list,
            pending,
            on_action,
        );
        row_box.append(&downgrade_btn);
    }

    let uninstall_btn = action_button("edit-delete", "Uninstall package", "delete-btn");
    wire_action_button(
        &uninstall_btn,
        AppAction::Uninstall,
        pkg_name,
        &row_box,
        list,
        pending,
        on_action,
    );
    row_box.append(&uninstall_btn);

    let row = gtk4::ListBoxRow::new();
    row.set_selectable(false);
    row.set_activatable(false);
    row.set_child(Some(&row_box));
    row
}

pub(super) fn render_apps_list(
    list: &gtk4::ListBox,
    apps: &[AppItem],
    loading: bool,
    pending: &Rc<RefCell<Option<PendingAction>>>,
    on_action: Rc<dyn Fn(AppAction, String, gtk4::Box, gtk4::ListBox)>,
) {
    clear_list(list);
    if loading && apps.is_empty() {
        list.append(&placeholder_row("Loading..."));
        return;
    }
    if apps.is_empty() {
        list.append(&placeholder_row(&trans("settings.apps_no_apps")));
        return;
    }
    for app in apps {
        list.append(&build_row(
            &app.name,
            &app.exec,
            app.icon.as_deref(),
            app.can_downgrade,
            &app.pkg_name,
            list,
            pending,
            &on_action,
        ));
    }
}

pub(super) fn render_pkgs_list(
    list: &gtk4::ListBox,
    pkgs: &[PkgItem],
    loading: bool,
    pending: &Rc<RefCell<Option<PendingAction>>>,
    on_action: Rc<dyn Fn(AppAction, String, gtk4::Box, gtk4::ListBox)>,
) {
    clear_list(list);
    if loading && pkgs.is_empty() {
        list.append(&placeholder_row("Loading..."));
        return;
    }
    if pkgs.is_empty() {
        list.append(&placeholder_row(&trans("settings.apps_no_packages")));
        return;
    }
    for pkg in pkgs {
        list.append(&build_row(
            &pkg.name,
            &pkg.version,
            Some(&pkg.name),
            pkg.can_downgrade,
            &pkg.name,
            list,
            pending,
            &on_action,
        ));
    }
}
