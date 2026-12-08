use super::transition::{fade_in_lock, schedule_blur_transition, LockTransition};
use super::wallpaper::build_wallpaper_img;
use super::widgets::{
    build_clock_labels, build_primary_card, setup_clock_timer, setup_focus_management,
};
use crate::application::commands::lock::{AuthenticateCommand, AuthenticateHandler};
use crate::application::ports::DesktopPort;
use crate::domain::ports::PasswordVerifier;
use common::constants::lock::{LOCK_NAMESPACE, LOCK_STACK_TRANSITION, LOCK_STATUS_RESET};
use common::enums::{LockAuthenticationOutcome, LockKeyboardRole};
use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use services::i18n::trans;
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};

fn setup_auth_handler<V: PasswordVerifier + 'static>(
    auth: Rc<AuthenticateHandler<V>>,
    on_unlock: Rc<dyn Fn()>,
    entry: &gtk4::PasswordEntry,
    status_label: &gtk4::Label,
    card_box: &gtk4::Box,
) {
    let username = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
    let entry_clone = entry.clone();
    let status_label_clone = status_label.clone();
    let card_clone = card_box.clone();

    entry.connect_activate(move |_| {
        let password = entry_clone.text().to_string();
        entry_clone.set_text("");

        let outcome = auth.execute(AuthenticateCommand {
            username: username.clone(),
            password,
        });

        match outcome {
            LockAuthenticationOutcome::Granted => on_unlock(),
            LockAuthenticationOutcome::Denied => {
                status_label_clone.set_text(&trans("lock.status_incorrect"));
                status_label_clone.add_css_class("error");
                card_clone.add_css_class("shake-error");

                let status_lbl = status_label_clone.clone();
                let card_box_ref = card_clone.clone();
                glib::timeout_add_local_once(LOCK_STATUS_RESET, move || {
                    status_lbl.set_text(&trans("lock.status"));
                    status_lbl.remove_css_class("error");
                    card_box_ref.remove_css_class("shake-error");
                });
            }
        }
    });
}

pub(super) fn create_lock_window<V: PasswordVerifier + 'static>(
    app: &gtk4::Application,
    monitor: Option<&gtk4::gdk::Monitor>,
    keyboard_role: LockKeyboardRole,
    transition_image: Option<&Path>,
    transition_stacks: Rc<RefCell<Vec<LockTransition>>>,
    auth: Rc<AuthenticateHandler<V>>,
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
    window.set_opacity(0.0);

    if let Some(m) = monitor {
        window.set_monitor(Some(m));
    }

    window.add_css_class("lock-window");
    window.connect_close_request(|_| glib::Propagation::Stop);

    let overlay = gtk4::Overlay::new();

    let bg_picture = build_wallpaper_img(None, desktop.as_ref());
    overlay.set_child(Some(&bg_picture));

    let tint_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    tint_box.add_css_class("lock-tint");
    tint_box.set_hexpand(true);
    tint_box.set_vexpand(true);
    overlay.add_overlay(&tint_box);

    let center_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    center_box.set_valign(gtk4::Align::Center);
    center_box.set_halign(gtk4::Align::Center);
    center_box.set_hexpand(true);
    center_box.set_vexpand(true);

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
        );
        setup_focus_management(&window, &card_box.entry);
        center_box.append(&card_box.card_box);
    } else {
        let (clock_label, date_label) = build_clock_labels();
        setup_clock_timer(&clock_label, &date_label);
        center_box.append(&clock_label);
        center_box.append(&date_label);
    }

    overlay.add_overlay(&center_box);

    let transition = transition_image.map(|path| {
        let stack = gtk4::Stack::new();
        stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
        stack.set_transition_duration(LOCK_STACK_TRANSITION.as_millis() as u32);
        stack.set_hexpand(true);
        stack.set_vexpand(true);
        stack.add_css_class("lock-transition-image");

        let picture = gtk4::Picture::for_filename(path);
        picture.set_can_shrink(true);
        picture.set_content_fit(gtk4::ContentFit::Cover);
        picture.set_hexpand(true);
        picture.set_vexpand(true);
        stack.add_named(&picture, Some("blur-0"));
        overlay.add_overlay(&stack);
        let transition = LockTransition {
            stack,
            cancelled: Rc::new(Cell::new(false)),
            last_blur_frame: Rc::new(Cell::new(0)),
        };
        (transition, path.to_path_buf())
    });
    if let Some((transition, _)) = transition.as_ref() {
        transition_stacks.borrow_mut().push(transition.clone());
    }

    window.set_child(Some(&overlay));
    window.present();
    fade_in_lock(&window);

    if let Some((transition, image_path)) = transition {
        schedule_blur_transition(transition, image_path);
    }

    window
}
