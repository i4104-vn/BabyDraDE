//! Unified desktop environment: wallpaper/grid, top bar and lock screen.

mod bus;
pub mod desktop;
pub mod lock;
mod startup;
pub mod topbar;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::Application;
use services::protocol::Event;
use std::time::Duration;

/// Builds the single GTK application and runs the desktop environment.
pub fn run() {
    if std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "wayland");
    }

    let app = Application::builder()
        .application_id(bus::OWNER)
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_startup(|_| {
        services::config::ensure_babydra_dirs();
        ui_kit::init_theme();
        glib::timeout_add_local_once(Duration::ZERO, services::tray::start_tray_host);
    });

    app.connect_activate(attach);

    app.run_with_args::<&str>(&[]);
}

fn attach(app: &Application) {
    desktop::attach(app);
    topbar::attach(app);

    let app = app.clone();
    glib::timeout_add_local(Duration::from_millis(250), move || {
        for event in bus::drain() {
            match event {
                Event::ConfigReloaded => desktop::bridge::mark_reload(),
                Event::LockScreen => lock::request(),
                event @ Event::ImeStateChanged { .. } => topbar::bridge::dispatch_ime_event(&event),
                _ => {}
            }
        }

        if lock::take_request() {
            lock::show(&app);
        }

        glib::ControlFlow::Continue
    });
}
