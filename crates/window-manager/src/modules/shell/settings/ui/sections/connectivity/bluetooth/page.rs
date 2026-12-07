use super::rows::render_device_list;
use super::service::{get_bt_devices, is_bluetooth_enabled, set_bluetooth_enabled, BtDevice};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::channel;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
struct BtUiState {
    enabled: bool,
    loading: bool,
    devices: Vec<BtDevice>,
}

/// Builds the Bluetooth settings page and returns it as a widget.
pub(crate) fn build_bluetooth() -> gtk4::Widget {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    main_box.set_vexpand(true);
    main_box.set_valign(gtk4::Align::Fill);

    let header_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_row.set_margin_bottom(4);

    let title_lbl = gtk4::Label::new(Some(&trans("settings.bt_title")));
    title_lbl.add_css_class("settings-page-title");
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.set_hexpand(true);
    header_row.append(&title_lbl);

    let status_lbl = gtk4::Label::new(Some(&trans("settings.off")));
    status_lbl.add_css_class("settings-row-desc");
    status_lbl.set_valign(gtk4::Align::Center);
    header_row.append(&status_lbl);

    let switch = gtk4::Switch::new();
    switch.set_active(false);
    switch.set_valign(gtk4::Align::Center);
    switch.set_cursor_from_name(Some("pointer"));
    header_row.append(&switch);

    let refresh_btn = gtk4::Button::new();
    refresh_btn.add_css_class("icon-btn");
    refresh_btn.add_css_class("circular");
    refresh_btn.set_cursor_from_name(Some("pointer"));
    refresh_btn.set_valign(gtk4::Align::Center);
    refresh_btn.set_size_request(34, 34);
    refresh_btn.set_child(Some(&ui_kit::get_icon("refresh", 16)));
    refresh_btn.set_tooltip_text(Some(&trans("settings.refresh")));
    header_row.append(&refresh_btn);

    main_box.append(&header_row);

    let glass_card = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    glass_card.add_css_class("glass-panel");
    glass_card.set_vexpand(true);
    glass_card.set_valign(gtk4::Align::Fill);

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_valign(gtk4::Align::Fill);

    let list_box = gtk4::ListBox::new();
    list_box.set_selection_mode(gtk4::SelectionMode::None);
    scroll.set_child(Some(&list_box));
    glass_card.append(&scroll);
    main_box.append(&glass_card);

    let state = Rc::new(RefCell::new(BtUiState {
        enabled: false,
        loading: true,
        devices: Vec::new(),
    }));
    let scan_in_flight = Rc::new(Cell::new(false));
    let status_in_flight = Rc::new(Cell::new(false));
    let switch_syncing = Rc::new(Cell::new(false));

    let weak_self: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));

    let render_devices: Rc<dyn Fn()> = {
        let list_c = list_box.clone();
        let state_c = Rc::clone(&state);
        let slot_c = Rc::clone(&weak_self);
        Rc::new(move || {
            let slot = Rc::clone(&slot_c);
            let reload_cb: Rc<dyn Fn()> = Rc::new(move || {
                if let Some(cb) = slot.borrow().as_ref() {
                    cb();
                }
            });
            let state_ref = state_c.borrow();
            render_device_list(
                &list_c,
                state_ref.enabled,
                state_ref.loading,
                &state_ref.devices,
                reload_cb,
            );
        })
    };

    let trigger_refresh: Rc<dyn Fn()> = {
        let list_c = list_box.clone();
        let state_c = Rc::clone(&state);
        let scan_c = Rc::clone(&scan_in_flight);
        let render_c = Rc::clone(&render_devices);
        Rc::new(move || {
            if !list_c.is_mapped() {
                return;
            }
            let (enabled, is_empty) = {
                let state_ref = state_c.borrow();
                (state_ref.enabled, state_ref.devices.is_empty())
            };
            if !enabled || scan_c.get() {
                return;
            }
            scan_c.set(true);
            if is_empty {
                state_c.borrow_mut().loading = true;
                render_c();
            }
            let (tx, rx) = channel::<Vec<BtDevice>>();
            let _ = common::threading::spawn_named("babydra-bt-scan", move || {
                let _ = tx.send(get_bt_devices());
            });
            let list_in = list_c.clone();
            let state_in = Rc::clone(&state_c);
            let scan_in = Rc::clone(&scan_c);
            let render_in = Rc::clone(&render_c);
            glib::timeout_add_local(Duration::from_millis(60), move || {
                let Ok(devs) = rx.try_recv() else {
                    return glib::ControlFlow::Continue;
                };
                scan_in.set(false);
                let mut state_ref = state_in.borrow_mut();
                let changed = state_ref.devices != devs || state_ref.loading;
                state_ref.devices = devs;
                state_ref.loading = false;
                drop(state_ref);
                if changed && list_in.is_mapped() {
                    render_in();
                }
                glib::ControlFlow::Break
            });
        })
    };
    *weak_self.borrow_mut() = Some(Rc::clone(&trigger_refresh));
    render_devices();

    let refresh_trigger = Rc::clone(&trigger_refresh);
    refresh_btn.connect_clicked(move |_| refresh_trigger());

    let map_trigger = Rc::clone(&trigger_refresh);
    list_box.connect_map(move |_| map_trigger());

    let periodic_trigger = Rc::clone(&trigger_refresh);
    let periodic_list = list_box.clone();
    glib::timeout_add_local(Duration::from_secs(5), move || {
        if periodic_list.is_mapped() {
            periodic_trigger();
        }
        glib::ControlFlow::Continue
    });

    let sync_toggle: Rc<dyn Fn(bool)> = {
        let switch_c = switch.clone();
        let label_c = status_lbl.clone();
        let state_c = Rc::clone(&state);
        let guard_c = Rc::clone(&switch_syncing);
        Rc::new(move |enabled: bool| {
            guard_c.set(true);
            switch_c.set_active(enabled);
            label_c.set_text(&trans(if enabled {
                "settings.on"
            } else {
                "settings.off"
            }));
            {
                let mut state_ref = state_c.borrow_mut();
                state_ref.enabled = enabled;
                if !enabled {
                    state_ref.devices.clear();
                    state_ref.loading = false;
                }
            }
            guard_c.set(false);
        })
    };

    let (tx_status, rx_status) = channel::<bool>();

    let initial_tx = tx_status.clone();
    let initial_guard = Rc::clone(&status_in_flight);
    initial_guard.set(true);
    let _ = common::threading::spawn_named("babydra-bt-status-initial", move || {
        let _ = initial_tx.send(is_bluetooth_enabled());
    });

    let drain_state = Rc::clone(&state);
    let drain_sync = Rc::clone(&sync_toggle);
    let drain_guard = Rc::clone(&status_in_flight);
    let drain_list = list_box.clone();
    let drain_trigger = Rc::clone(&trigger_refresh);
    let drain_render = Rc::clone(&render_devices);
    glib::timeout_add_local(Duration::from_millis(100), move || {
        while let Ok(enabled) = rx_status.try_recv() {
            drain_guard.set(false);
            let changed = drain_state.borrow().enabled != enabled;
            (drain_sync)(enabled);
            if changed && drain_list.is_mapped() {
                if enabled {
                    drain_trigger();
                } else {
                    drain_render();
                }
            }
        }
        glib::ControlFlow::Continue
    });

    let poll_tx = tx_status.clone();
    let poll_guard = Rc::clone(&status_in_flight);
    let poll_list = list_box.clone();
    glib::timeout_add_local(Duration::from_secs(2), move || {
        if poll_list.is_mapped() && !poll_guard.get() {
            poll_guard.set(true);
            let tx = poll_tx.clone();
            let _ = common::threading::spawn_named("babydra-bt-status", move || {
                let _ = tx.send(is_bluetooth_enabled());
            });
        }
        glib::ControlFlow::Continue
    });

    let initial_trigger = Rc::clone(&trigger_refresh);
    glib::timeout_add_local(Duration::from_millis(300), move || {
        initial_trigger();
        glib::ControlFlow::Break
    });

    let switch_guard = Rc::clone(&switch_syncing);
    let switch_label = status_lbl.clone();
    let switch_state = Rc::clone(&state);
    let switch_render = Rc::clone(&render_devices);
    let switch_trigger = Rc::clone(&trigger_refresh);
    switch.connect_state_set(move |_, active| {
        if switch_guard.get() {
            return glib::Propagation::Proceed;
        }
        switch_label.set_text(&trans(if active {
            "settings.on"
        } else {
            "settings.off"
        }));
        let _ = common::threading::spawn_named("babydra-bt-power", move || {
            set_bluetooth_enabled(active);
        });
        {
            let mut state_ref = switch_state.borrow_mut();
            state_ref.enabled = active;
            if !active {
                state_ref.devices.clear();
                state_ref.loading = false;
            }
        }
        if active {
            switch_trigger();
        } else {
            switch_render();
        }
        glib::Propagation::Proceed
    });

    main_box.upcast()
}
