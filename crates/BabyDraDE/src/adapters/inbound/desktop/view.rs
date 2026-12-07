use super::{grid, wallpaper};
use crate::adapters::inbound::preload;
use crate::application::ports::DesktopPort;
use grid::DesktopGrid;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Overlay};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer};
use std::sync::Arc;
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};
use wallpaper::{WallpaperApply, WallpaperFreeze};

fn build_desktop_window(
    app: &Application,
    desktop: Arc<dyn DesktopPort>,
) -> (
    ApplicationWindow,
    WallpaperFreeze,
    WallpaperApply,
    DesktopGrid,
) {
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

    let (wallpaper_widget, freeze_wallpaper, wallpaper_apply) =
        wallpaper::create_wallpaper_w(desktop.clone());
    let (desktop_grid, grid_apply) = grid::create_desktop_grid(&window, desktop);

    overlay.set_child(Some(&wallpaper_widget));
    overlay.add_overlay(&desktop_grid);

    window.set_child(Some(&overlay));

    (window, freeze_wallpaper, wallpaper_apply, grid_apply)
}

pub(crate) fn attach(app: &Application, desktop: Arc<dyn DesktopPort>) {
    let (window, _freeze, wallpaper_apply, grid) = build_desktop_window(app, desktop.clone());
    window.present();

    let wallpaper_port = desktop.clone();
    preload::spawn_preload(
        "babydra-wallpaper-startup",
        move || wallpaper::load_wallpaper_data(wallpaper_port.as_ref()),
        move |wallpaper| {
            wallpaper_apply.apply(wallpaper);
        },
    );

    preload::spawn_preload(
        "babydra-desktop-entries-startup",
        move || desktop.entries(),
        move |entries| {
            grid.apply_entries(entries);
        },
    );
}
