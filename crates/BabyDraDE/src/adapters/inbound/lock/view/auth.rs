use crate::adapters::inbound::preload;
use crate::application::commands::lock::{AuthenticateCommand, AuthenticateHandler};
use crate::application::ports::PasswordVerifier;
use animation::gtk::{play, AnimationGeneration, GpuLayerBox, PlayOptions};
use common::constants::lock::LOCK_STATUS_RESET;
use common::enums::LockAuthenticationOutcome;
use gtk4::glib;
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

fn shake_lock_card(card: &GpuLayerBox, generation: &AnimationGeneration) {
    let guard = generation.begin();

    play(
        card.upcast_ref::<gtk4::Widget>(),
        animation::shake(),
        PlayOptions::new().cancel(guard),
    );
}

pub(super) fn setup_auth_handler<V: PasswordVerifier + Send + Sync + 'static>(
    auth: Arc<AuthenticateHandler<V>>,
    on_unlock: Rc<dyn Fn()>,
    entry: &gtk4::PasswordEntry,
    status_label: &gtk4::Label,
    card_box: &gtk4::Box,
    card_layer: &GpuLayerBox,
) {
    let username = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
    let entry_clone = entry.clone();
    let status_label_clone = status_label.clone();
    let card_clone = card_box.clone();
    let card_layer_clone = card_layer.clone();
    let verifying = Rc::new(Cell::new(false));
    let shake_generation = AnimationGeneration::new();

    entry.connect_activate(move |_| {
        if verifying.get() {
            return;
        }
        let password = entry_clone.text().to_string();
        entry_clone.set_text("");
        verifying.set(true);
        entry_clone.set_sensitive(false);

        let auth = auth.clone();
        let username = username.clone();
        let verifying = verifying.clone();
        let entry = entry_clone.clone();
        let status_label = status_label_clone.clone();
        let card_box = card_clone.clone();
        let card_layer = card_layer_clone.clone();
        let shake_generation = shake_generation.clone();
        let on_unlock = on_unlock.clone();

        preload::spawn_preload(
            "babydra-lock-auth",
            move || auth.execute(&AuthenticateCommand { username, password }),
            move |outcome| {
                verifying.set(false);
                match outcome {
                    LockAuthenticationOutcome::Granted => on_unlock(),
                    LockAuthenticationOutcome::Denied => {
                        entry.set_sensitive(true);
                        entry.grab_focus();
                        status_label.set_text(&trans("lock.status_incorrect"));
                        status_label.add_css_class("error");
                        card_box.add_css_class("shake-error");
                        shake_lock_card(&card_layer, &shake_generation);

                        let status_lbl = status_label.clone();
                        let card_box_ref = card_box.clone();
                        glib::timeout_add_local_once(LOCK_STATUS_RESET, move || {
                            status_lbl.set_text(&trans("lock.status"));
                            status_lbl.remove_css_class("error");
                            card_box_ref.remove_css_class("shake-error");
                        });
                    }
                }
            },
        );
    });
}
