use super::console::{clear_list, placeholder_row, wire_action_button};
use crate::adapters::inbound::tools::settings::ui;
use common::enums::AppPackageAction as AppAction;
use gtk4::prelude::*;
use services::i18n::trans;
use services::system::packages::{DesktopAppEntry as AppItem, InstalledPackage as PkgItem};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
pub(crate) struct PendingAction {
    pub(crate) action: AppAction,
    pub(crate) pkg_name: String,
    pub(crate) row: gtk4::Box,
    pub(crate) parent: gtk4::ListBox,
}

fn action_button(icon: &str, tooltip: &str, kind: &str) -> gtk4::Button {
    ui::icon_button(icon, tooltip, 16, Some(kind))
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

fn render_list<T>(
    list: &gtk4::ListBox,
    items: &[T],
    loading: bool,
    empty_message: &str,
    mut build_item_row: impl FnMut(&T) -> gtk4::ListBoxRow,
) {
    clear_list(list);
    if loading && items.is_empty() {
        list.append(&placeholder_row("Loading..."));
        return;
    }
    if items.is_empty() {
        list.append(&placeholder_row(empty_message));
        return;
    }
    for item in items {
        list.append(&build_item_row(item));
    }
}

pub(crate) fn render_apps_list(
    list: &gtk4::ListBox,
    apps: &[AppItem],
    loading: bool,
    pending: &Rc<RefCell<Option<PendingAction>>>,
    on_action: Rc<dyn Fn(AppAction, String, gtk4::Box, gtk4::ListBox)>,
) {
    render_list(
        list,
        apps,
        loading,
        &trans("settings.apps_no_apps"),
        |app| {
            build_row(
                &app.name,
                &app.exec,
                app.icon.as_deref(),
                app.can_downgrade,
                &app.pkg_name,
                list,
                pending,
                &on_action,
            )
        },
    );
}

pub(crate) fn render_pkgs_list(
    list: &gtk4::ListBox,
    pkgs: &[PkgItem],
    loading: bool,
    pending: &Rc<RefCell<Option<PendingAction>>>,
    on_action: Rc<dyn Fn(AppAction, String, gtk4::Box, gtk4::ListBox)>,
) {
    render_list(
        list,
        pkgs,
        loading,
        &trans("settings.apps_no_packages"),
        |pkg| {
            build_row(
                &pkg.name,
                &pkg.version,
                Some(&pkg.name),
                pkg.can_downgrade,
                &pkg.name,
                list,
                pending,
                &on_action,
            )
        },
    );
}
