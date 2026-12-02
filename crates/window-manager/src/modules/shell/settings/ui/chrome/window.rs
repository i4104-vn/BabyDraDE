use gtk4::prelude::*;
use services::i18n::trans;

use super::{header, sidebar};
use crate::modules::shell::settings::models::SystemInfo;
use crate::modules::shell::settings::ui::sections;

pub(crate) fn open() {
    let app = gtk4::Application::builder()
        .application_id("org.babydra.settings")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(|app| {
        ui_kit::init_theme();
        build_window(app);
    });
    let _ = app.run_with_args::<&str>(&[]);
}

fn build_window(app: &gtk4::Application) {
    let window = gtk4::ApplicationWindow::new(app);
    window.add_css_class("settings-window");
    window.set_title(Some(&trans("settings.title")));
    window.set_default_size(760, 980);
    window.set_decorated(false);

    let app_on_close = app.clone();
    window.connect_close_request(move |_| {
        app_on_close.quit();
        glib::Propagation::Stop
    });

    let body = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    body.set_hexpand(true);
    body.set_vexpand(true);

    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    content.set_hexpand(true);
    content.set_vexpand(true);
    content.append(&header::build_header(app, &window));

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);

    let view = gtk4::Box::new(gtk4::Orientation::Vertical, 24);
    view.add_css_class("settings-content");
    let info = SystemInfo::read();
    view.append(&sections::build_about(&info));
    view.append(&sections::build_hardware(&info));
    scroll.set_child(Some(&view));
    content.append(&scroll);

    body.append(&sidebar::build_sidebar());
    body.append(&content);

    window.set_child(Some(&body));
    window.present();
}
