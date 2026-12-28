use super::rows::render_device_list;
use crate::adapters::inbound::tools::settings::ui;
use crate::application::ports::{BluetoothPort, BtDevice};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

pub(super) type WeakRefreshCallback = Rc<RefCell<Option<Rc<dyn Fn()>>>>;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct BtUiState {
    pub(super) enabled: bool,
    pub(super) loading: bool,
    pub(super) devices: Vec<BtDevice>,
}

pub(super) fn create_render_callback(
    list_box: &gtk4::ListBox,
    state: &Rc<RefCell<BtUiState>>,
    weak_self: &WeakRefreshCallback,
    bluetooth: &Arc<dyn BluetoothPort>,
) -> Rc<dyn Fn()> {
    let list_c = list_box.clone();
    let state_c = Rc::clone(state);
    let slot_c = Rc::clone(weak_self);
    let bt_render = Arc::clone(bluetooth);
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
            Arc::clone(&bt_render),
        );
    })
}

pub(super) fn create_refresh_trigger(
    list_box: &gtk4::ListBox,
    state: &Rc<RefCell<BtUiState>>,
    scan_in_flight: &Rc<Cell<bool>>,
    render_devices: &Rc<dyn Fn()>,
    bluetooth: &Arc<dyn BluetoothPort>,
) -> Rc<dyn Fn()> {
    let list_c = list_box.clone();
    let state_c = Rc::clone(state);
    let scan_c = Rc::clone(scan_in_flight);
    let render_c = Rc::clone(render_devices);
    let bt_scan_all = Arc::clone(bluetooth);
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
        let bt_scan = Arc::clone(&bt_scan_all);
        let _ = common::threading::spawn_named("babydra-bt-scan", move || {
            let _ = tx.send(bt_scan.devices());
        });
        let list_in = list_c.clone();
        let state_in = Rc::clone(&state_c);
        let scan_in = Rc::clone(&scan_c);
        let render_in = Rc::clone(&render_c);
        ui::poll_channel(rx, Duration::from_millis(60), move |devs| {
            scan_in.set(false);
            let mut state_ref = state_in.borrow_mut();
            let changed = state_ref.devices != devs || state_ref.loading;
            state_ref.devices = devs;
            state_ref.loading = false;
            drop(state_ref);
            if changed && list_in.is_mapped() {
                render_in();
            }
        });
    })
}

pub(super) fn wire_status_polling(
    list_box: &gtk4::ListBox,
    switch: &gtk4::Switch,
    status_lbl: &gtk4::Label,
    state: &Rc<RefCell<BtUiState>>,
    switch_syncing: &Rc<Cell<bool>>,
    trigger_refresh: &Rc<dyn Fn()>,
    render_devices: &Rc<dyn Fn()>,
    bluetooth: &Arc<dyn BluetoothPort>,
) {
    let sync_toggle: Rc<dyn Fn(bool)> = {
        let switch_c = switch.clone();
        let label_c = status_lbl.clone();
        let state_c = Rc::clone(state);
        let guard_c = Rc::clone(switch_syncing);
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

    let (tx_status, rx_status): (Sender<bool>, Receiver<bool>) = channel();
    let status_in_flight = Rc::new(Cell::new(true));
    let initial_tx = tx_status.clone();
    let bt_initial = Arc::clone(bluetooth);
    let _ = common::threading::spawn_named("babydra-bt-status-initial", move || {
        let _ = initial_tx.send(bt_initial.enabled());
    });

    let drain_state = Rc::clone(state);
    let drain_sync = Rc::clone(&sync_toggle);
    let drain_guard = Rc::clone(&status_in_flight);
    let drain_list = list_box.clone();
    let drain_trigger = Rc::clone(trigger_refresh);
    let drain_render = Rc::clone(render_devices);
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

    let poll_tx = tx_status;
    let poll_guard = Rc::clone(&status_in_flight);
    let poll_list = list_box.clone();
    let bt_poll = Arc::clone(bluetooth);
    glib::timeout_add_local(Duration::from_secs(2), move || {
        if poll_list.is_mapped() && !poll_guard.get() {
            poll_guard.set(true);
            let tx = poll_tx.clone();
            let bt_status = Arc::clone(&bt_poll);
            let _ = common::threading::spawn_named("babydra-bt-status", move || {
                let _ = tx.send(bt_status.enabled());
            });
        }
        glib::ControlFlow::Continue
    });
}
