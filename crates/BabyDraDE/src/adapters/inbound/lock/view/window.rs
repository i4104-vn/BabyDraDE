use super::super::runtime::state;
use super::transition::{
    animate_lock_enter, create_motion_box, LockBackdropWidget, LockTransition,
};
use super::wallpaper::load_or_cached_wallpaper;
use super::widgets::{build_clock_labels, build_primary_card, setup_clock_timer};
use crate::adapters::inbound::preload;
use crate::application::commands::lock::{AuthenticateCommand, AuthenticateHandler};
use crate::application::ports::{DesktopPort, PasswordVerifier};
use animation::gtk::{play, AnimationGeneration, GpuLayerBox, PlayOptions};
use common::constants::lock::{LOCK_NAMESPACE, LOCK_STATUS_RESET};
use common::enums::{LockAuthenticationOutcome, LockKeyboardRole};
use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use services::i18n::trans;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};

fn shake_lock_card(card: &GpuLayerBox, generation: &AnimationGeneration) {
    let guard = generation.begin();

    play(
        card.upcast_ref::<gtk4::Widget>(),
        crate::domain::motion::lock_shake(),
        PlayOptions::new().cancel(guard),
    );
}

fn setup_auth_handler<V: PasswordVerifier + Send + Sync + 'static>(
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
            move || auth.execute(AuthenticateCommand { username, password }),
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

pub(in crate::adapters::inbound::lock) fn create_lock_window<
    V: PasswordVerifier + Send + Sync + 'static,
>(
    app: &gtk4::Application,
    monitor: Option<&gtk4::gdk::Monitor>,
    keyboard_role: LockKeyboardRole,
    transitions: &mut Vec<LockTransition>,
    auth: Arc<AuthenticateHandler<V>>,
    on_unlock: Rc<dyn Fn()>,
    desktop: Arc<dyn DesktopPort>,
) -> gtk4::ApplicationWindow {
    let window = gtk4::ApplicationWindow::new(app);

    let primary = matches!(keyboard_role, LockKeyboardRole::Primary);
    let kbd_mode = if primary {
        KeyboardMode::Exclusive
    } else {
        KeyboardMode::None
    };

    init_layer_window(
        &window,
        &LayerWindowConfig {
            layer: Layer::Overlay,
            keyboard_mode: kbd_mode,
            exclusive_zone: -1,
            anchors: &[
                (Edge::Top, true),
                (Edge::Bottom, true),
                (Edge::Left, true),
                (Edge::Right, true),
            ],
            margin_bottom: 0,
            namespace: Some(LOCK_NAMESPACE),
        },
    );
    window.set_opacity(1.0);

    if let Some(m) = monitor {
        window.set_monitor(Some(m));
    }

    window.add_css_class("lock-window");
    window.connect_close_request(|_| glib::Propagation::Stop);

    let backdrop = LockBackdropWidget::new();
    let backdrop_for_async = backdrop.clone();
    if let Some(texture) = load_or_cached_wallpaper(desktop.clone(), move |texture| {
        backdrop_for_async.set_texture(Some(texture));
    }) {
        backdrop.set_texture(Some(texture));
    }

    let center_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    center_box.set_valign(gtk4::Align::Center);
    center_box.set_halign(gtk4::Align::Center);
    center_box.set_hexpand(true);
    center_box.set_vexpand(true);

    let mut bottom_cava = None;
    let mut black_screen = None;
    if primary {
        let (clock_label, date_label) = build_clock_labels();
        setup_clock_timer(&clock_label, &date_label);

        let card_box = build_primary_card(&clock_label, &date_label, desktop.as_ref());
        setup_auth_handler(
            auth,
            on_unlock,
            &card_box.entry,
            &card_box.status_label,
            &card_box.card_box,
            &card_box.card_layer,
        );
        center_box.append(&card_box.card_layer);

        let monitor_width = monitor.map_or(0, |m| m.geometry().width());
        let monitor_height = monitor.map_or(0, |m| m.geometry().height());
        let cava_source = Rc::new(super::cava::LockCavaSource::new());
        let bottom_bar = super::cava::build_bottom_bar(&card_box.card_box, &cava_source);
        let black_bar = super::cava::build_black_bar(&cava_source);
        let cava_started = cava_source.start(monitor_width, bottom_bar.clone(), black_bar.clone());
        if cava_started {
            bottom_cava = Some(bottom_bar);
        }

        let black = state::build_black_screen(cava_started.then_some(black_bar), monitor_height);
        state::setup_lock_state(&window, &card_box, &black);
        black_screen = Some(black);
    } else {
        let (clock_label, date_label) = build_clock_labels();
        setup_clock_timer(&clock_label, &date_label);
        center_box.append(&clock_label);
        center_box.append(&date_label);
    }

    let motion_box = create_motion_box(&center_box);

    let overlay = gtk4::Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);
    overlay.set_child(Some(&backdrop));
    overlay.add_overlay(&motion_box);
    if let Some(bottom_cava) = bottom_cava {
        overlay.add_overlay(&bottom_cava);
    }
    if let Some(black_screen) = black_screen {
        overlay.add_overlay(&black_screen.screen);
    }

    let transition = LockTransition::new(backdrop, motion_box);
    let compositor_driven = crate::adapters::outbound::protocol::is_compositor_connected();
    if compositor_driven {
        transition.show_immediately();
    }
    transitions.push(transition.clone());

    window.set_child(Some(&overlay));
    window.present();
    if !compositor_driven {
        animate_lock_enter(transition);
    }

    window
}
