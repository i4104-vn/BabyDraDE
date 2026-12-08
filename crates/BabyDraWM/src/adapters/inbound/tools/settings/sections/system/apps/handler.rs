use super::dialog::PasswordDialog;
use super::rows::{self, PendingAction};
use super::service::{self, AppAction, AppItem, PkgItem};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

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
    let (tx, rx) = std::sync::mpsc::channel::<(Vec<AppItem>, Vec<PkgItem>)>();
    let _ = common::threading::spawn_named("babydra-apps-scan", move || {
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
        let _ = tx.send((apps, pkgs));
    });

    let apps_list = widgets.apps_list.clone();
    let pkgs_list = widgets.pkgs_list.clone();
    let search_entry = widgets.search_entry.clone();
    let refresh_btn = widgets.refresh_btn.clone();
    let pending_c = Rc::clone(pending);
    let apps_data_c = Rc::clone(apps_data);
    let pkgs_data_c = Rc::clone(pkgs_data);
    let _ = glib::timeout_add_local(Duration::from_millis(60), move || {
        let Ok((apps, pkgs)) = rx.try_recv() else {
            return glib::ControlFlow::Continue;
        };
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
        glib::ControlFlow::Break
    });
}

pub(super) fn wire_actions(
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
        rows::render_apps_list(
            &widgets_ref.apps_list,
            &[],
            true,
            &pending_refresh,
            Rc::clone(&on_action_refresh),
        );
        rows::render_pkgs_list(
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

    let pending_submit = Rc::clone(pending);
    let console_card = widgets.console_card.clone();
    let console_title = widgets.console_title.clone();
    let text_buffer = widgets.text_buffer.clone();
    let console_scroll = widgets.console_scroll.clone();
    let progress_bar = widgets.progress_bar.clone();

    dialog.connect_submit(move |password| {
        let Some(password) = password else {
            return;
        };
        if password.trim().is_empty() {
            return;
        }
        let Some(action) = pending_submit.borrow_mut().take() else {
            return;
        };

        console_card.set_visible(true);
        text_buffer.set_text("");
        progress_bar.set_fraction(0.05);

        let title_key = match action.action {
            AppAction::Uninstall => "settings.apps_uninstall_log_title",
            AppAction::Downgrade => "settings.apps_downgrade_log_title",
        };
        console_title.set_text(&format!("{} - {}", trans(title_key), action.pkg_name));

        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let action_type = action.action;
        let pkg_name = action.pkg_name;
        let row = action.row;
        let parent = action.parent;

        let thread_action = action_type;
        let thread_pkg = pkg_name.clone();
        let thread_password = password;
        let progress_tx = tx.clone();
        let _ = common::threading::spawn_named("babydra-apps-action", move || {
            let result = service::run_pacman_action(
                thread_action,
                &thread_pkg,
                &thread_password,
                move |line| {
                    let _ = progress_tx.send(line);
                },
            );
            match result {
                Ok(()) => {
                    let key = match thread_action {
                        AppAction::Uninstall => "settings.apps_uninstall_success",
                        AppAction::Downgrade => "settings.apps_downgrade_success",
                    };
                    let message = trans(key).replace("{}", &thread_pkg);
                    let _ = tx.send(format!("\n{message}"));
                }
                Err(err) => {
                    let _ = tx.send(format!("\nError: {err}"));
                }
            }
        });

        let buffer_c = text_buffer.clone();
        let scroll_c = console_scroll.clone();
        let progress_c = progress_bar.clone();
        let row_c = row.clone();
        let parent_c = parent.clone();
        let check_action = action_type;

        let _ = glib::timeout_add_local(Duration::from_millis(50), move || loop {
            match rx.try_recv() {
                Ok(line) => {
                    let mut iter = buffer_c.end_iter();
                    buffer_c.insert(&mut iter, &format!("{line}\n"));

                    let adjustment = scroll_c.vadjustment();
                    adjustment.set_value(adjustment.upper() - adjustment.page_size());

                    if line.contains("checking dependencies") || line.contains("loading packages") {
                        progress_c.set_fraction(0.25);
                    } else if line.contains("removing")
                        || line.contains("downgrading")
                        || line.contains("upgrading")
                    {
                        progress_c.set_fraction(0.50);
                    } else if line.contains("post-transaction hooks") || line.contains("(1/") {
                        progress_c.set_fraction(0.75);
                    } else if line.contains("(2/") {
                        progress_c.set_fraction(0.90);
                    } else {
                        progress_c.pulse();
                    }

                    if line.contains("Error:")
                        || line.contains("thành công")
                        || line.contains("successfully")
                    {
                        if !line.contains("Error:") {
                            progress_c.set_fraction(1.0);
                            if check_action == AppAction::Uninstall {
                                parent_c.remove(&row_c);
                            }
                        }
                        return glib::ControlFlow::Break;
                    }
                }
                Err(TryRecvError::Empty) => return glib::ControlFlow::Continue,
                Err(TryRecvError::Disconnected) => {
                    progress_c.set_fraction(1.0);
                    if check_action == AppAction::Uninstall {
                        parent_c.remove(&row_c);
                    }
                    return glib::ControlFlow::Break;
                }
            }
        });
    });
}
