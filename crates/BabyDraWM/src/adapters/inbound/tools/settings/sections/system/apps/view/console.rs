use super::rows::PendingAction;
use common::enums::AppPackageAction as AppAction;
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;

pub(super) struct ConsoleOverlay {
    pub(super) card: gtk4::Box,
    pub(super) title: gtk4::Label,
    pub(super) close_btn: gtk4::Button,
    pub(super) scroll: gtk4::ScrolledWindow,
    pub(super) progress: gtk4::ProgressBar,
    pub(super) buffer: gtk4::TextBuffer,
}

pub(super) fn build_console_overlay() -> ConsoleOverlay {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    card.add_css_class("auth-dialog-card");
    card.set_halign(gtk4::Align::Center);
    card.set_valign(gtk4::Align::Center);
    card.set_width_request(480);
    card.set_visible(false);

    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    header.set_hexpand(true);
    let icon = ui_kit::get_icon("terminal", 18);
    icon.set_pixel_size(18);
    header.append(&icon);
    let title = gtk4::Label::new(Some(&trans("settings.apps_uninstall_log_title")));
    title.add_css_class("settings-row-title");
    title.set_halign(gtk4::Align::Start);
    title.set_hexpand(true);
    header.append(&title);
    card.append(&header);

    let progress = gtk4::ProgressBar::new();
    progress.add_css_class("console-progress");
    progress.set_fraction(0.0);
    card.append(&progress);

    let text_view = gtk4::TextView::new();
    text_view.set_editable(false);
    text_view.set_cursor_visible(false);
    text_view.set_monospace(true);
    text_view.add_css_class("console-log-text");
    let buffer = text_view.buffer();
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Automatic);
    scroll.set_height_request(240);
    scroll.set_child(Some(&text_view));
    card.append(&scroll);

    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions.set_halign(gtk4::Align::End);
    let close_btn = gtk4::Button::with_label(&trans("explore.settings_close"));
    close_btn.add_css_class("connect-pill-btn");
    close_btn.set_cursor_from_name(Some("pointer"));
    actions.append(&close_btn);
    card.append(&actions);

    ConsoleOverlay {
        card,
        title,
        close_btn,
        scroll,
        progress,
        buffer,
    }
}

pub(super) fn wire_action_button(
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

pub(super) fn clear_list(list: &gtk4::ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

pub(super) fn placeholder_row(text: &str) -> gtk4::ListBoxRow {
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
