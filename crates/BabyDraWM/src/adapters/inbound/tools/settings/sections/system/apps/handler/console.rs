use super::super::view::{PasswordDialog, PendingAction};
use common::enums::AppPackageAction as AppAction;
use services::system::packages as service;
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

pub(super) fn wire_console_submit(
    dialog: &PasswordDialog,
    pending: &Rc<RefCell<Option<PendingAction>>>,
    card: &gtk4::Box,
    title: &gtk4::Label,
    buffer: &gtk4::TextBuffer,
    scroll: &gtk4::ScrolledWindow,
    progress: &gtk4::ProgressBar,
) {
    let pending_submit = Rc::clone(pending);
    let console_card = card.clone();
    let console_title = title.clone();
    let text_buffer = buffer.clone();
    let console_scroll = scroll.clone();
    let progress_bar = progress.clone();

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
