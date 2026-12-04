use std::cell::RefCell;

use gtk4::{gio::ApplicationFlags, prelude::*, Application, ApplicationWindow};

use super::{desktop, topbar};

thread_local! {
    static DESKTOP_FREEZE: RefCell<Option<desktop::wallpaper::WallpaperFreeze>> = const { RefCell::new(None) };
}

pub(crate) fn initialize() -> Option<Application> {
    if let Err(error) = gtk4::init() {
        tracing::warn!("GTK initialization failed; desktop and topbar are unavailable: {error}");
        return None;
    }

    let app = Application::builder()
        .application_id("org.babydrade.shell")
        .flags(ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_startup(|_| {
        services::config::ensure_babydra_dirs();
        ui_kit::init_theme();
        services::tray::start_tray_host();
    });

    app.connect_activate(|app| {
        let (desktop_window, freeze) = desktop::build_desktop_window(app);
        DESKTOP_FREEZE.with(|slot| *slot.borrow_mut() = Some(freeze));
        desktop_window.present();

        let topbar_window: ApplicationWindow = topbar::build_window(app);
        topbar_window.present();
    });

    if let Err(error) = app.register(None::<&gtk4::gio::Cancellable>) {
        tracing::warn!("cannot register shell application: {error}");
        return None;
    }
    app.activate();

    Some(app)
}
