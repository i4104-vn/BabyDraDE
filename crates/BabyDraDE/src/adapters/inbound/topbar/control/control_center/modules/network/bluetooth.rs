use crate::application::ports::{BluetoothCommandPort, BluetoothReadPort};
use common::threading;
use gtk4::glib;
use services::i18n::trans;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use ui_kit::components::{create_toggle_tile, update_toggle_state, ToggleTileContext};

pub fn create_bt_tile(
    reader: Arc<dyn BluetoothReadPort>,
    commands: Arc<dyn BluetoothCommandPort>,
) -> gtk4::Button {
    let title = trans("control.bluetooth");
    let initial_on = Arc::new(AtomicBool::new(false));

    let initial_on_clone = initial_on.clone();
    let (btn, sub_label) = create_toggle_tile(ToggleTileContext {
        icon_name: "bluetooth",
        title: &title,
        subtitle: &trans("control.off"),
        extra_css: "",
        active: false,
        on_toggle: move |new_active| {
            initial_on_clone.store(new_active, Ordering::SeqCst);
            let commands = commands.clone();
            let _ = threading::spawn_named("babydra-bluetooth-toggle", move || {
                let state = if new_active {
                    common::enums::BluetoothPowerState::Enabled
                } else {
                    common::enums::BluetoothPowerState::Disabled
                };
                commands.set_bluetooth_enabled(state);
            });
        },
    });

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(bool, String)>();
    let sub_lbl_c = sub_label;
    let btn_c = btn.clone();
    glib::spawn_future_local(async move {
        if let Some((on, sub_text)) = rx.recv().await {
            sub_lbl_c.set_text(&sub_text);
            update_toggle_state(&btn_c, on, "bluetooth");
        }
    });

    let _ = threading::spawn_named("babydra-bluetooth-query", move || {
        let on = reader.bluetooth_enabled();
        initial_on.store(on, Ordering::SeqCst);
        let sub_text = if on {
            trans("control.on")
        } else {
            trans("control.off")
        };
        let _ = tx.send((on, sub_text));
    });

    btn
}
