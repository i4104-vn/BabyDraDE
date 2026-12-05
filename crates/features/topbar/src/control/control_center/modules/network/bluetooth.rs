use gtk4::glib;
use services::i18n::trans;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use ui_kit::components::{create_toggle_tile, update_toggle_state, ToggleTileContext};

fn is_bluetooth_enabled() -> bool {
    if let Ok(output) = Command::new("bluetoothctl").arg("show").output() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        stdout.contains("Powered: yes")
    } else {
        false
    }
}

fn set_bluetooth_enabled(enable: bool) {
    let arg = if enable { "on" } else { "off" };
    let _ = Command::new("bluetoothctl").args(["power", arg]).output();
}

pub fn create_bt_tile() -> gtk4::Button {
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
            let _ = threading::spawn_named("babydra-bluetooth-toggle", move || {
                set_bluetooth_enabled(new_active);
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

<<<<<<< HEAD
    std::thread::spawn(move || {
=======
    let _ = threading::spawn_named("babydra-bluetooth-query", move || {
>>>>>>> refs/remotes/origin/main
        let on = is_bluetooth_enabled();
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
