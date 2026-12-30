use super::super::runtime::{self, black_screen};
use super::auth::setup_auth_handler;
use super::transition::{
    animate_lock_enter, create_motion_box, LockBackdropWidget, LockTransition,
};
use super::wallpaper::load_or_cached_wallpaper;
use super::widgets::{build_clock_labels, build_primary_card, setup_clock_timer};
use crate::application::commands::lock::AuthenticateHandler;
use crate::application::ports::{DesktopPort, PasswordVerifier};
use common::constants::lock::LOCK_NAMESPACE;
use common::enums::LockKeyboardRole;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};

fn configure_lock_window(
    window: &gtk4::ApplicationWindow,
    monitor: Option<&gtk4::gdk::Monitor>,
    primary: bool,
) {
    let kbd_mode = if primary {
        KeyboardMode::Exclusive
    } else {
        KeyboardMode::None
    };

    init_layer_window(
        window,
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
}

fn attach_primary_panel<V: PasswordVerifier + Send + Sync + 'static>(
    window: &gtk4::ApplicationWindow,
    center_box: &gtk4::Box,
    monitor: Option<&gtk4::gdk::Monitor>,
    auth: Arc<AuthenticateHandler<V>>,
    on_unlock: Rc<dyn Fn()>,
    desktop: &dyn DesktopPort,
) -> (Option<gtk4::DrawingArea>, Option<black_screen::BlackScreen>) {
    let (clock_label, date_label) = build_clock_labels();
    setup_clock_timer(&clock_label, &date_label);

    let card_box = build_primary_card(&clock_label, &date_label, desktop);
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
    let black = black_screen::build_black_screen(cava_started.then_some(black_bar), monitor_height);
    runtime::setup_lock_state(window, &card_box, &black);

    (cava_started.then_some(bottom_bar), Some(black))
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
    configure_lock_window(&window, monitor, primary);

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

    let (bottom_cava, black_screen) = if primary {
        attach_primary_panel(
            &window,
            &center_box,
            monitor,
            auth,
            on_unlock,
            desktop.as_ref(),
        )
    } else {
        let (clock_label, date_label) = build_clock_labels();
        setup_clock_timer(&clock_label, &date_label);
        center_box.append(&clock_label);
        center_box.append(&date_label);
        (None, None)
    };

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
        animate_lock_enter(&transition);
    }

    window
}
