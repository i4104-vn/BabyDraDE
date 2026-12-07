pub mod bridge;
pub mod grid;
pub mod wallpaper;
use crate::adapters::inbound::gtk::desktop::grid::DesktopGrid;
use crate::adapters::inbound::gtk::desktop::wallpaper::{
    load_wallpaper_data, WallpaperApply, WallpaperFreeze,
};
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Overlay};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer};
use services::desktop::fetch_desktop_entries;
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};

fn build_desktop_window(
    app: &Application,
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

    let (wallpaper_widget, freeze_wallpaper, wallpaper_apply) = wallpaper::create_wallpaper_w();
    let (desktop_grid, grid_apply) = grid::create_desktop_grid(&window);

    overlay.set_child(Some(&wallpaper_widget));
    overlay.add_overlay(&desktop_grid);

    window.set_child(Some(&overlay));

    (window, freeze_wallpaper, wallpaper_apply, grid_apply)
}

pub(crate) fn attach(app: &Application) {
    let (window, _freeze, wallpaper_apply, grid) = build_desktop_window(app);
    window.present();

    crate::adapters::outbound::preload::spawn_preload(
        "babydra-wallpaper-startup",
        load_wallpaper_data,
        move |wallpaper| {
            wallpaper_apply.apply(wallpaper);
        },
    );

    crate::adapters::outbound::preload::spawn_preload(
        "babydra-desktop-entries-startup",
        fetch_desktop_entries,
        move |entries| {
            grid.apply_entries(entries);
        },
    );
}
