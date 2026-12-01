use gtk4::prelude::*;
use gtk4::{Align, CenterBox, Label};
use ui_kit::icons::get_icon;

pub(super) fn build_greeting() -> gtk4::Widget {
    let content = CenterBox::builder()
        .css_classes(["notch-content", "welcome-notch"])
        .hexpand(true)
        .build();

    let logo = get_icon("logo", 16);
    logo.set_margin_start(4);
    content.set_start_widget(Some(&logo));

    let user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
    let greeting = Label::builder()
        .label(format!("Hi, {user}"))
        .halign(Align::Center)
        .css_classes(["island-title", "notch-player-text"])
        .build();
    content.set_center_widget(Some(&greeting));

    let spacer = gtk4::Box::builder().width_request(20).build();
    content.set_end_widget(Some(&spacer));
    content.upcast()
}
