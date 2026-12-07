use super::list::populate_wifi_list;
use gtk4::prelude::*;
use services::i18n::trans;
use services::system::wifi::{
    connect_wifi, get_wifi_enabled, scan_wifi_networks, set_wifi_enabled, WifiNetwork,
};
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) fn build_wifi() -> gtk4::Widget {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    main_box.set_vexpand(true);
    main_box.set_valign(gtk4::Align::Fill);

    let header_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_row.set_margin_bottom(4);

    let page_title = gtk4::Label::new(Some(&trans("settings.wifi_title")));
    page_title.add_css_class("settings-page-title");
    page_title.set_halign(gtk4::Align::Start);
    page_title.set_hexpand(true);
    header_row.append(&page_title);

    let search_entry = gtk4::Entry::new();
    search_entry.set_placeholder_text(Some(&trans("settings.wifi_search_placeholder")));
    search_entry.add_css_class("sidebar-search-entry");
    search_entry.set_width_request(200);
    header_row.append(&search_entry);

    let refresh_btn = gtk4::Button::new();
    refresh_btn.add_css_class("icon-btn");
    refresh_btn.add_css_class("circular");
    refresh_btn.set_cursor_from_name(Some("pointer"));
    refresh_btn.set_valign(gtk4::Align::Center);
    refresh_btn.set_size_request(34, 34);
    refresh_btn.set_child(Some(&ui_kit::get_icon("refresh", 16)));
    header_row.append(&refresh_btn);

    let initial_enabled = get_wifi_enabled();
    let status_lbl = gtk4::Label::new(Some(if initial_enabled { "On" } else { "Off" }));
    status_lbl.add_css_class("settings-row-desc");
    status_lbl.set_valign(gtk4::Align::Center);
    header_row.append(&status_lbl);

    let toggle = gtk4::Switch::new();
    toggle.set_active(initial_enabled);
    toggle.set_valign(gtk4::Align::Center);
    toggle.set_cursor_from_name(Some("pointer"));
    header_row.append(&toggle);
    main_box.append(&header_row);

    let pw_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    pw_bar.add_css_class("glass-panel");
    pw_bar.set_visible(false);
    let pw_entry = gtk4::PasswordEntry::new();
    pw_entry.set_show_peek_icon(true);
    pw_entry.set_hexpand(true);
    let pw_connect_btn = gtk4::Button::with_label("Connect");
    pw_connect_btn.add_css_class("suggested-action");
    let pw_cancel_btn = gtk4::Button::with_label("Cancel");
    pw_bar.append(&pw_entry);
    pw_bar.append(&pw_connect_btn);
    pw_bar.append(&pw_cancel_btn);
    main_box.append(&pw_bar);

    let glass_card = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    glass_card.add_css_class("glass-panel");
    glass_card.set_vexpand(true);
    glass_card.set_valign(gtk4::Align::Fill);

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);

    let list_box = gtk4::ListBox::new();
    list_box.set_selection_mode(gtk4::SelectionMode::None);
    scroll.set_child(Some(&list_box));
    glass_card.append(&scroll);
    main_box.append(&glass_card);

    let cached_networks: Rc<RefCell<Vec<WifiNetwork>>> = Rc::new(RefCell::new(Vec::new()));
    let wifi_enabled_state = Rc::new(RefCell::new(initial_enabled));
    let pending_ssid: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    let trigger_scan: Rc<dyn Fn()> = {
        let list_c = list_box.clone();
        let search_c = search_entry.clone();
        let cache_c = Rc::clone(&cached_networks);
        let enabled_c = Rc::clone(&wifi_enabled_state);
        let pw_bar_c = pw_bar.clone();
        let pw_entry_c = pw_entry.clone();
        let pending_c = Rc::clone(&pending_ssid);
        let weak_self: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let weak_slot = Rc::clone(&weak_self);
        let f: Rc<dyn Fn()> = Rc::new(move || {
            let (tx, rx) = std::sync::mpsc::channel::<(bool, Vec<WifiNetwork>)>();
            let _ = common::threading::spawn_named("babydra-wifi-scan", move || {
                let enabled = get_wifi_enabled();
                let nets = if enabled {
                    scan_wifi_networks()
                } else {
                    Vec::new()
                };
                let _ = tx.send((enabled, nets));
            });

            let list_in = list_c.clone();
            let search_in = search_c.clone();
            let cache_in = Rc::clone(&cache_c);
            let enabled_in = Rc::clone(&enabled_c);
            let pw_bar_in = pw_bar_c.clone();
            let pw_entry_in = pw_entry_c.clone();
            let pending_in = Rc::clone(&pending_c);
            let slot_in = Rc::clone(&weak_slot);
            glib::timeout_add_local(std::time::Duration::from_millis(60), move || {
                if let Ok((enabled, nets)) = rx.try_recv() {
                    *enabled_in.borrow_mut() = enabled;
                    *cache_in.borrow_mut() = nets;
                    let reload_cb = {
                        let slot = Rc::clone(&slot_in);
                        move || {
                            if let Some(cb) = slot.borrow().as_ref() {
                                cb();
                            }
                        }
                    };
                    populate_wifi_list(
                        &list_in,
                        &cache_in.borrow(),
                        enabled,
                        &search_in.text(),
                        &pw_bar_in,
                        &pw_entry_in,
                        &pending_in,
                        reload_cb,
                    );
                    glib::ControlFlow::Break
                } else {
                    glib::ControlFlow::Continue
                }
            });
        });
        *weak_self.borrow_mut() = Some(Rc::clone(&f));
        f
    };

    trigger_scan();

    let scan_refresh = Rc::clone(&trigger_scan);
    refresh_btn.connect_clicked(move |_| scan_refresh());

    let scan_toggle = Rc::clone(&trigger_scan);
    let status_lbl_c = status_lbl.clone();
    toggle.connect_state_set(move |_, active| {
        status_lbl_c.set_text(if active { "On" } else { "Off" });
        let scan_c = Rc::clone(&scan_toggle);
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let _ = common::threading::spawn_named("babydra-wifi-toggle", move || {
            let _ = set_wifi_enabled(active);
            let _ = tx.send(());
        });
        glib::timeout_add_local(std::time::Duration::from_millis(60), move || {
            if rx.try_recv().is_ok() {
                scan_c();
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
        glib::Propagation::Proceed
    });

    let list_s = list_box.clone();
    let cache_s = Rc::clone(&cached_networks);
    let enabled_s = Rc::clone(&wifi_enabled_state);
    let pw_bar_s = pw_bar.clone();
    let pw_entry_s = pw_entry.clone();
    let pending_s = Rc::clone(&pending_ssid);
    let scan_s = Rc::clone(&trigger_scan);
    search_entry.connect_changed(move |entry| {
        let scan_cb = Rc::clone(&scan_s);
        populate_wifi_list(
            &list_s,
            &cache_s.borrow(),
            *enabled_s.borrow(),
            &entry.text(),
            &pw_bar_s,
            &pw_entry_s,
            &pending_s,
            move || scan_cb(),
        );
    });

    let pw_bar_cancel = pw_bar.clone();
    pw_cancel_btn.connect_clicked(move |_| {
        pw_bar_cancel.set_visible(false);
    });

    let pw_bar_conn = pw_bar.clone();
    let pw_entry_conn = pw_entry.clone();
    let pending_conn = Rc::clone(&pending_ssid);
    let scan_conn = Rc::clone(&trigger_scan);
    pw_connect_btn.connect_clicked(move |_| {
        let Some(ssid) = pending_conn.borrow().clone() else {
            return;
        };
        let password = pw_entry_conn.text().to_string();
        pw_bar_conn.set_visible(false);
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        let _ = common::threading::spawn_named("babydra-wifi-pw-connect", move || {
            let _ = tx.send(connect_wifi(&ssid, Some(&password)));
        });
        let scan_c = Rc::clone(&scan_conn);
        glib::timeout_add_local(std::time::Duration::from_millis(60), move || {
            if rx.try_recv().is_ok() {
                scan_c();
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    });

    main_box.upcast()
}
