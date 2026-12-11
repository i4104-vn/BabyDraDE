use super::rows::{self, PendingAction};
use super::service::{self, AppAction, AppItem, PkgItem};
use crate::adapters::inbound::tools::settings::ui;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

mod actions;
mod console;

pub(super) use actions::wire_actions;

pub(super) struct AppsWidgets {
    pub(super) apps_list: gtk4::ListBox,
    pub(super) pkgs_list: gtk4::ListBox,
    pub(super) search_entry: gtk4::Entry,
    pub(super) refresh_btn: gtk4::Button,
    pub(super) tab_apps_btn: gtk4::Button,
    pub(super) tab_pkgs_btn: gtk4::Button,
    pub(super) stack: gtk4::Stack,
    pub(super) console_card: gtk4::Box,
    pub(super) console_title: gtk4::Label,
    pub(super) console_close_btn: gtk4::Button,
    pub(super) console_scroll: gtk4::ScrolledWindow,
    pub(super) progress_bar: gtk4::ProgressBar,
    pub(super) text_buffer: gtk4::TextBuffer,
}

pub(super) fn filter_list_box(list: &gtk4::ListBox, query: &str) {
    let query_lower = query.to_lowercase();
    let mut child = list.first_child();
    while let Some(item) = child {
        let mut visible = false;
        if query_lower.is_empty() {
            visible = true;
        } else if let Some(row) = item.downcast_ref::<gtk4::ListBoxRow>() {
            if let Some(row_box) = row
                .child()
                .and_then(|widget| widget.downcast::<gtk4::Box>().ok())
            {
                let mut text_child = row_box.first_child();
                while let Some(text) = text_child {
                    if let Some(text_box) = text.downcast_ref::<gtk4::Box>() {
                        let mut label_child = text_box.first_child();
                        while let Some(label) = label_child {
                            if let Some(lbl) = label.downcast_ref::<gtk4::Label>() {
                                if lbl.text().as_str().to_lowercase().contains(&query_lower) {
                                    visible = true;
                                    break;
                                }
                            }
                            label_child = label.next_sibling();
                        }
                    }
                    if visible {
                        break;
                    }
                    text_child = text.next_sibling();
                }
            }
        }
        item.set_visible(visible);
        child = item.next_sibling();
    }
}

pub(super) fn fetch_apps_and_pkgs_async(
    widgets: &AppsWidgets,
    apps_data: &Rc<RefCell<Vec<AppItem>>>,
    pkgs_data: &Rc<RefCell<Vec<PkgItem>>>,
    pending: &Rc<RefCell<Option<PendingAction>>>,
    on_action: Rc<dyn Fn(AppAction, String, gtk4::Box, gtk4::ListBox)>,
) {
    let apps_list = widgets.apps_list.clone();
    let pkgs_list = widgets.pkgs_list.clone();
    let search_entry = widgets.search_entry.clone();
    let refresh_btn = widgets.refresh_btn.clone();
    let pending_c = Rc::clone(pending);
    let apps_data_c = Rc::clone(apps_data);
    let pkgs_data_c = Rc::clone(pkgs_data);
    ui::spawn_and_poll(
        "babydra-apps-scan",
        || {
            let apps = service::scan_desktop_apps()
                .into_iter()
                .map(|mut app| {
                    app.can_downgrade = service::find_cached_pkg(&app.pkg_name).is_some();
                    app
                })
                .collect::<Vec<_>>();
            let pkgs = service::get_installed_pkgs()
                .into_iter()
                .take(250)
                .map(|mut pkg| {
                    pkg.can_downgrade = service::find_cached_pkg(&pkg.name).is_some();
                    pkg
                })
                .collect::<Vec<_>>();
            (apps, pkgs)
        },
        Duration::from_millis(60),
        move |(apps, pkgs)| {
            *apps_data_c.borrow_mut() = apps.clone();
            *pkgs_data_c.borrow_mut() = pkgs.clone();

            rows::render_apps_list(&apps_list, &apps, false, &pending_c, on_action.clone());
            rows::render_pkgs_list(&pkgs_list, &pkgs, false, &pending_c, on_action.clone());

            let query = search_entry.text();
            if !query.is_empty() {
                filter_list_box(&apps_list, &query);
                filter_list_box(&pkgs_list, &query);
            }
            refresh_btn.set_sensitive(true);
        },
    );
}
