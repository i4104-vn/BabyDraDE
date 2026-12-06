pub mod bridge;
pub mod grid;
pub mod wallpaper;

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Overlay};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer};
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};

use crate::wallpaper::WallpaperFreeze;

pub fn build_desktop_window(app: &Application) -> (ApplicationWindow, WallpaperFreeze) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("BabyDraDE Desktop")
        .decorated(false)
        .build();

    init_layer_window(
        &window,
        &LayerWindowConfig {
            layer: Layer::Background,
            keyboard_mode: KeyboardMode::None,
            exclusive_zone: -1,
            anchors: &[
                (Edge::Top, true),
                (Edge::Bottom, true),
                (Edge::Left, true),
                (Edge::Right, true),
            ],
            margin_bottom: 0,
            namespace: Some("babydra-desktop"),
        },
    );

    window.add_css_class("desktop-window");

    let overlay = Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);

    let (wallpaper_widget, freeze_wallpaper) = wallpaper::create_wallpaper_w();
    let (desktop_grid, _rebuild) = grid::create_desktop_grid(&window);

    overlay.set_child(Some(&wallpaper_widget));
    overlay.add_overlay(&desktop_grid);

    window.set_child(Some(&overlay));

    (window, freeze_wallpaper)
}

pub fn run() {
    if std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "wayland");
    }

    let app = Application::builder()
        .application_id("org.babydrade.desktop")
        .flags(gtk4::gio::ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_startup(|_| {
        services::config::ensure_babydra_dirs();
        ui_kit::init_theme();
    });

    app.connect_activate(|app| {
        let (window, _freeze) = build_desktop_window(app);
        window.present();
    });

    app.run_with_args::<&str>(&[]);
}
