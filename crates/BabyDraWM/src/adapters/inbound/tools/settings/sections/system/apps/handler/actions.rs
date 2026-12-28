use super::super::view::{self, PasswordDialog, PendingAction};
use super::console;
use super::widgets::{fetch_apps_and_pkgs_async, filter_list_box, AppsWidgets};
use common::enums::AppPackageAction as AppAction;
use services::system::packages::{DesktopAppEntry as AppItem, InstalledPackage as PkgItem};
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) fn wire_actions(
    widgets: &AppsWidgets,
    dialog: &PasswordDialog,
    pending: &Rc<RefCell<Option<PendingAction>>>,
    apps_data: &Rc<RefCell<Vec<AppItem>>>,
    pkgs_data: &Rc<RefCell<Vec<PkgItem>>>,
    on_action: Rc<dyn Fn(AppAction, String, gtk4::Box, gtk4::ListBox)>,
) {
    let tab_apps = widgets.tab_apps_btn.clone();
    let tab_pkgs = widgets.tab_pkgs_btn.clone();
    let stack_apps = widgets.stack.clone();
    widgets.tab_apps_btn.connect_clicked(move |_| {
        stack_apps.set_visible_child_name("apps");
        tab_apps.add_css_class("active");
        tab_pkgs.remove_css_class("active");
    });

    let tab_pkgs = widgets.tab_pkgs_btn.clone();
    let tab_apps = widgets.tab_apps_btn.clone();
    let stack_pkgs = widgets.stack.clone();
    widgets.tab_pkgs_btn.connect_clicked(move |_| {
        stack_pkgs.set_visible_child_name("packages");
        tab_pkgs.add_css_class("active");
        tab_apps.remove_css_class("active");
    });

    let apps_list = widgets.apps_list.clone();
    let pkgs_list = widgets.pkgs_list.clone();
    widgets.search_entry.connect_changed(move |entry| {
        let query = entry.text();
        filter_list_box(&apps_list, &query);
        filter_list_box(&pkgs_list, &query);
    });

    let console_card_close = widgets.console_card.clone();
    widgets.console_close_btn.connect_clicked(move |_| {
        console_card_close.set_visible(false);
    });

    let pending_refresh = Rc::clone(pending);
    let on_action_refresh = Rc::clone(&on_action);
    let widgets_ref = AppsWidgets {
        apps_list: widgets.apps_list.clone(),
        pkgs_list: widgets.pkgs_list.clone(),
        search_entry: widgets.search_entry.clone(),
        refresh_btn: widgets.refresh_btn.clone(),
        tab_apps_btn: widgets.tab_apps_btn.clone(),
        tab_pkgs_btn: widgets.tab_pkgs_btn.clone(),
        stack: widgets.stack.clone(),
        console_card: widgets.console_card.clone(),
        console_title: widgets.console_title.clone(),
        console_close_btn: widgets.console_close_btn.clone(),
        console_scroll: widgets.console_scroll.clone(),
        progress_bar: widgets.progress_bar.clone(),
        text_buffer: widgets.text_buffer.clone(),
    };
    let apps_data_ref = Rc::clone(apps_data);
    let pkgs_data_ref = Rc::clone(pkgs_data);
    widgets.refresh_btn.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        view::render_apps_list(
            &widgets_ref.apps_list,
            &[],
            true,
            &pending_refresh,
            Rc::clone(&on_action_refresh),
        );
        view::render_pkgs_list(
            &widgets_ref.pkgs_list,
            &[],
            true,
            &pending_refresh,
            Rc::clone(&on_action_refresh),
        );
        fetch_apps_and_pkgs_async(
            &widgets_ref,
            &apps_data_ref,
            &pkgs_data_ref,
            &pending_refresh,
            Rc::clone(&on_action_refresh),
        );
    });

    console::wire_console_submit(
        dialog,
        pending,
        &widgets.console_card,
        &widgets.console_title,
        &widgets.text_buffer,
        &widgets.console_scroll,
        &widgets.progress_bar,
    );
}
