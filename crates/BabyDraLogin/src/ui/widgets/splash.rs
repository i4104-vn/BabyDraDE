use common::constants::greeter::{
    GREETER_AVATAR_SIZE, GREETER_SPLASH_CONTENT_SPACING, GREETER_SPLASH_OUTER_SPACING,
    GREETER_SPLASH_SPINNER_SIZE,
};
use gtk4::prelude::*;
use gtk4::{Align, Label, Orientation, Spinner};

pub(crate) struct SplashWidget {
    pub(crate) container: gtk4::Box,
}

pub(crate) fn build() -> SplashWidget {
    let container = gtk4::Box::new(Orientation::Vertical, GREETER_SPLASH_OUTER_SPACING);
    container.set_valign(Align::Center);
    container.set_halign(Align::Center);
    container.add_css_class("splash-box");

    let content = gtk4::Box::new(Orientation::Vertical, GREETER_SPLASH_CONTENT_SPACING);
    content.set_halign(Align::Center);

    let logo_wrapper = gtk4::Box::new(Orientation::Vertical, 0);
    logo_wrapper.add_css_class("splash-logo-wrapper");
    logo_wrapper.set_halign(Align::Center);
    logo_wrapper.append(&ui_kit::icons::get_logo_png(GREETER_AVATAR_SIZE));

    let title = Label::new(Some(&services::trans("greeter.os_name")));
    title.add_css_class("splash-title");
    let subtitle = Label::new(Some(&services::trans("greeter.initializing")));
    subtitle.add_css_class("splash-subtitle");

    let spinner = Spinner::new();
    spinner.add_css_class("splash-spinner");
    spinner.set_size_request(GREETER_SPLASH_SPINNER_SIZE, GREETER_SPLASH_SPINNER_SIZE);
    spinner.start();

    content.append(&logo_wrapper);
    content.append(&title);
    content.append(&subtitle);
    content.append(&spinner);
    container.append(&content);

    SplashWidget { container }
}
