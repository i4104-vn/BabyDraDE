use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use services::i18n::trans;

use super::dialog::PasswordDialog;
use super::handler::{self, AppsWidgets};
use super::rows::{self, PendingAction};
use super::service::{self, AppAction, AppItem, PkgItem};

/// Builds the Installed Apps and Packages settings section.
pub(crate) fn build_apps() -> gtk4::Widget {
    let root = gtk4::Overlay::new();
    root.set_hexpand(true);

    let container = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    container.set_hexpand(true);
    container.set_vexpand(true);
    container.set_valign(gtk4::Align::Fill);
    root.set_child(Some(&container));

    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header.set_margin_bottom(4);

    let title = gtk4::Label::new(Some(&trans("settings.apps_title")));
    title.add_css_class("settings-page-title");
    title.set_halign(gtk4::Align::Start);
    title.set_hexpand(true);
    title.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    let search_entry = gtk4::Entry::new();
    search_entry.set_placeholder_text(Some(&trans("settings.apps_search_placeholder")));
    search_entry.add_css_class("sidebar-search-entry");
    search_entry.set_width_request(260);
    search_entry.set_valign(gtk4::Align::Center);

    let refresh_btn = gtk4::Button::new();
    refresh_btn.add_css_class("icon-btn");
    refresh_btn.add_css_class("circular");
    refresh_btn.set_cursor_from_name(Some("pointer"));
    refresh_btn.set_valign(gtk4::Align::Center);
    refresh_btn.set_size_request(34, 34);
    let refresh_icon = ui_kit::get_icon("refresh", 16);
    refresh_icon.set_pixel_size(16);
    refresh_btn.set_child(Some(&refresh_icon));
    refresh_btn.set_tooltip_text(Some(&trans("settings.refresh")));

    header.append(&title);
    header.append(&search_entry);
    header.append(&refresh_btn);
    container.append(&header);

    let tabs = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    tabs.add_css_class("settings-tab-bar");
    tabs.set_halign(gtk4::Align::Start);
    tabs.set_margin_bottom(8);

    let tab_apps_btn = gtk4::Button::with_label(&trans("settings.apps_tab_apps"));
    tab_apps_btn.add_css_class("app-tab-btn");
    tab_apps_btn.add_css_class("active");
    tab_apps_btn.set_cursor_from_name(Some("pointer"));

    let tab_pkgs_btn = gtk4::Button::with_label(&trans("settings.apps_tab_packages"));
    tab_pkgs_btn.add_css_class("app-tab-btn");
    tab_pkgs_btn.set_cursor_from_name(Some("pointer"));

    tabs.append(&tab_apps_btn);
    tabs.append(&tab_pkgs_btn);
    container.append(&tabs);

    let stack = gtk4::Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    stack.set_valign(gtk4::Align::Fill);
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);

    let apps_panel = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    apps_panel.add_css_class("glass-panel");
    apps_panel.set_hexpand(true);
    apps_panel.set_vexpand(true);
    apps_panel.set_valign(gtk4::Align::Fill);
    let apps_scroll = gtk4::ScrolledWindow::new();
    apps_scroll.set_hexpand(true);
    apps_scroll.set_vexpand(true);
    apps_scroll.set_valign(gtk4::Align::Fill);
    apps_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    let apps_list = gtk4::ListBox::new();
    apps_list.set_selection_mode(gtk4::SelectionMode::None);
    apps_scroll.set_child(Some(&apps_list));
    apps_panel.append(&apps_scroll);
    stack.add_named(&apps_panel, Some("apps"));

    let pkgs_panel = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    pkgs_panel.add_css_class("glass-panel");
    pkgs_panel.set_hexpand(true);
    pkgs_panel.set_vexpand(true);
    pkgs_panel.set_valign(gtk4::Align::Fill);
    let pkgs_scroll = gtk4::ScrolledWindow::new();
    pkgs_scroll.set_hexpand(true);
    pkgs_scroll.set_vexpand(true);
    pkgs_scroll.set_valign(gtk4::Align::Fill);
    pkgs_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    let pkgs_list = gtk4::ListBox::new();
    pkgs_list.set_selection_mode(gtk4::SelectionMode::None);
    pkgs_scroll.set_child(Some(&pkgs_list));
    pkgs_panel.append(&pkgs_scroll);
    stack.add_named(&pkgs_panel, Some("packages"));

    container.append(&stack);

    let console_card = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    console_card.add_css_class("auth-dialog-card");
    console_card.set_halign(gtk4::Align::Center);
    console_card.set_valign(gtk4::Align::Center);
    console_card.set_width_request(480);
    console_card.set_visible(false);

    let console_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    console_header.set_hexpand(true);
    let console_icon = ui_kit::get_icon("terminal", 18);
    console_icon.set_pixel_size(18);
    console_header.append(&console_icon);
    let console_title = gtk4::Label::new(Some(&trans("settings.apps_uninstall_log_title")));
    console_title.add_css_class("settings-row-title");
    console_title.set_halign(gtk4::Align::Start);
    console_title.set_hexpand(true);
    console_header.append(&console_title);
    console_card.append(&console_header);

    let progress_bar = gtk4::ProgressBar::new();
    progress_bar.add_css_class("console-progress");
    progress_bar.set_fraction(0.0);
    console_card.append(&progress_bar);

    let text_view = gtk4::TextView::new();
    text_view.set_editable(false);
    text_view.set_cursor_visible(false);
    text_view.set_monospace(true);
    text_view.add_css_class("console-log-text");
    let text_buffer = text_view.buffer();
    let console_scroll = gtk4::ScrolledWindow::new();
    console_scroll.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Automatic);
    console_scroll.set_height_request(240);
    console_scroll.set_child(Some(&text_view));
    console_card.append(&console_scroll);

    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions.set_halign(gtk4::Align::End);
    let console_close_btn = gtk4::Button::with_label(&trans("explore.settings_close"));
    console_close_btn.add_css_class("connect-pill-btn");
    console_close_btn.set_cursor_from_name(Some("pointer"));
    actions.append(&console_close_btn);
    console_card.append(&actions);

    let dialog = Rc::new(PasswordDialog::new());
    root.add_overlay(&dialog.container);
    root.add_overlay(&console_card);

    let widgets = AppsWidgets {
        apps_list: apps_list.clone(),
        pkgs_list: pkgs_list.clone(),
        search_entry: search_entry.clone(),
        refresh_btn: refresh_btn.clone(),
        tab_apps_btn: tab_apps_btn.clone(),
        tab_pkgs_btn: tab_pkgs_btn.clone(),
        stack: stack.clone(),
        console_card: console_card.clone(),
        console_title: console_title.clone(),
        console_close_btn: console_close_btn.clone(),
        console_scroll: console_scroll.clone(),
        progress_bar: progress_bar.clone(),
        text_buffer: text_buffer.clone(),
    };

    let pending: Rc<RefCell<Option<PendingAction>>> = Rc::new(RefCell::new(None));
    let apps_data: Rc<RefCell<Vec<AppItem>>> = Rc::new(RefCell::new(Vec::new()));
    let pkgs_data: Rc<RefCell<Vec<PkgItem>>> = Rc::new(RefCell::new(Vec::new()));

    let on_action: Rc<dyn Fn(AppAction, String, gtk4::Box, gtk4::ListBox)> = Rc::new({
        let dialog = Rc::clone(&dialog);
        move |action, pkg_name, _row, _list| {
            if action == AppAction::Downgrade && service::find_cached_pkg(&pkg_name).is_none() {
                return;
            }
            let (title, prompt) = match action {
                AppAction::Uninstall => (
                    "Uninstall Authentication",
                    format!("Enter sudo password to uninstall '{pkg_name}':"),
                ),
                AppAction::Downgrade => (
                    "Downgrade Authentication",
                    format!("Enter sudo password to downgrade '{pkg_name}' to cached version:"),
                ),
            };
            dialog.show_for(title, &prompt);
        }
    });

    rows::render_apps_list(&apps_list, &[], true, &pending, Rc::clone(&on_action));
    rows::render_pkgs_list(&pkgs_list, &[], true, &pending, Rc::clone(&on_action));

    handler::wire_actions(
        &widgets,
        dialog.as_ref(),
        &pending,
        &apps_data,
        &pkgs_data,
        Rc::clone(&on_action),
    );
    handler::fetch_apps_and_pkgs_async(
        &widgets,
        &apps_data,
        &pkgs_data,
        &pending,
        Rc::clone(&on_action),
    );

    root.upcast()
}
