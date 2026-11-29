
pub(crate) mod editor;
pub(crate) mod models;

use gtk4::prelude::*;
use gtk4::Application;

pub(crate) fn trigger() {
    capture::trigger();
}

pub(crate) fn open_editor(image_path: String, raw_pixels: Option<(String, i32, i32)>) {
    let app = Application::builder()
        .application_id("org.babydra.screenshot")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_activate(move |app| {
        ui_kit::init_theme();
        let raw = raw_pixels
            .as_ref()
            .map(|(path, width, height)| (path.as_str(), *width, *height));
        let window = editor::build_editor_ui(app, &image_path, raw);
        window.present();
    });

    let _exit_code = app.run_with_args::<&str>(&[]);
}

pub(crate) mod capture;
