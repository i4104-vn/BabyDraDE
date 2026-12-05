use gtk4::prelude::*;
use gtk4::{Align, ApplicationWindow, Orientation, Overlay, Picture};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer};
use ui_kit::layer_shell::{init_layer_window, LayerWindowConfig};

use super::widgets::{login, splash, top_bar};
use super::widgets::{login::LoginWidget, splash::SplashWidget, top_bar::TopBarWidget};

pub(crate) struct GreeterWidgets {
    pub(crate) window: ApplicationWindow,
    pub(crate) top_bar: TopBarWidget,
    pub(crate) splash: SplashWidget,
    pub(crate) login: LoginWidget,
    pub(crate) wallpaper: Picture,
}

fn load_css() {
    let provider = gtk4::CssProvider::new();
    provider.load_from_data(include_str!("../resources/greeter.css"));
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_USER,
        );
    }
}

fn build_wallpaper(user: Option<&str>) -> Picture {
    let picture = Picture::new();
    picture.set_can_shrink(true);
    picture.set_content_fit(gtk4::ContentFit::Cover);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    if let Some(user) = user {
        set_wallpaper_for_user(&picture, user);
    }
    picture
}

<<<<<<< HEAD
=======
pub(crate) fn set_wallpaper_for_user(picture: &Picture, user: &str) {
    match crate::config::lock_wallpaper_for_user(user) {
        Some(path) => picture.set_filename(Some(path)),
        None => picture.set_filename(None::<&std::path::Path>),
    }
}

>>>>>>> refs/remotes/origin/main
pub(crate) fn build_greeter_ui(app: &gtk4::Application) -> GreeterWidgets {
    ui_kit::init_theme();

    let window = ApplicationWindow::builder()
        .application(app)
        .title(services::trans("greeter.os_name"))
        .decorated(false)
        .build();

    init_layer_window(
        &window,
        &LayerWindowConfig {
            layer: Layer::Overlay,
            keyboard_mode: KeyboardMode::Exclusive,
            exclusive_zone: -1,
            anchors: &[
                (Edge::Top, true),
                (Edge::Bottom, true),
                (Edge::Left, true),
                (Edge::Right, true),
            ],
            margin_bottom: 0,
            namespace: Some("babydra-greeter"),
        },
    );
    window.fullscreen();
    load_css();

<<<<<<< HEAD
    let overlay = Overlay::new();
    overlay.set_child(Some(&build_wallpaper()));

    let tint = gtk4::Box::new(Orientation::Vertical, 0);
    tint.add_css_class("greeter-tint");
    overlay.add_overlay(&tint);

=======
>>>>>>> refs/remotes/origin/main
    let top_bar_widget = top_bar::build();
    let splash_widget = splash::build();
    let login_widget = login::build();
    let wallpaper = build_wallpaper(login_widget.selected_user().as_deref());

    let overlay = Overlay::new();
    overlay.set_child(Some(&wallpaper));

    let tint = gtk4::Box::new(Orientation::Vertical, 0);
    tint.add_css_class("greeter-tint");
    overlay.add_overlay(&tint);

    overlay.add_overlay(&top_bar_widget.container);

    let center = gtk4::Box::new(Orientation::Vertical, 0);
    center.set_valign(Align::Center);
    center.set_halign(Align::Center);
    center.append(&splash_widget.container);
    center.append(&login_widget.container);
    overlay.add_overlay(&center);

    window.set_child(Some(&overlay));

    GreeterWidgets {
        window,
        top_bar: top_bar_widget,
        splash: splash_widget,
        login: login_widget,
        wallpaper,
    }
}
