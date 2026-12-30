use super::polling::{
    create_refresh_trigger, create_render_callback, wire_status_polling, BtUiState,
};
use crate::adapters::inbound::tools::settings::ui;
use crate::application::ports::BluetoothPort;
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

/// Builds the Bluetooth settings page and returns it as a widget.
pub(crate) fn build_bluetooth(bluetooth: Arc<dyn BluetoothPort>) -> gtk4::Widget {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    main_box.set_vexpand(true);
    main_box.set_valign(gtk4::Align::Fill);

    let header_row = ui::page_header(&trans("settings.bt_title"));

    let status_lbl = gtk4::Label::new(Some(&trans("settings.off")));
    status_lbl.add_css_class("settings-row-desc");
    status_lbl.set_valign(gtk4::Align::Center);
    header_row.append(&status_lbl);

    let switch = gtk4::Switch::new();
    switch.set_active(false);
    switch.set_valign(gtk4::Align::Center);
    switch.set_cursor_from_name(Some("pointer"));
    header_row.append(&switch);

    let refresh_btn = ui::icon_button("refresh", &trans("settings.refresh"), 16, None);
    refresh_btn.set_size_request(34, 34);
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
    let switch_syncing = Rc::new(Cell::new(false));
    let weak_self: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));

    let render_devices = create_render_callback(&list_box, &state, &weak_self, &bluetooth);
    let trigger_refresh = create_refresh_trigger(
        &list_box,
        &state,
        &scan_in_flight,
        &render_devices,
        &bluetooth,
    );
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

    wire_status_polling(
        &list_box,
        &switch,
        &status_lbl,
        &state,
        &switch_syncing,
        &trigger_refresh,
        &render_devices,
        &bluetooth,
    );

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
    let bt_power = Arc::clone(&bluetooth);
    switch.connect_state_set(move |_, active| {
        if switch_guard.get() {
            return glib::Propagation::Proceed;
        }
        switch_label.set_text(&trans(if active {
            "settings.on"
        } else {
            "settings.off"
        }));
        let bt_set = Arc::clone(&bt_power);
        let _ = common::threading::spawn_named("babydra-bt-power", move || {
            let power = if active {
                common::enums::BluetoothPowerState::Enabled
            } else {
                common::enums::BluetoothPowerState::Disabled
            };
            bt_set.set_enabled(power);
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
