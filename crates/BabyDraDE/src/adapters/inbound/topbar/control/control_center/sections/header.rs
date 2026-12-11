use crate::application::ports::TopbarCommandPort;
use gtk4::prelude::*;
use services::i18n::trans;
use std::sync::Arc;
use ui_kit::components::{create_icon_button, IconButtonContext};
use ui_kit::icons::get_icon;
use ui_kit::theme::{is_dark_mode, set_dark_mode};

pub fn create_header_row(commands: Arc<dyn TopbarCommandPort>) -> gtk4::Box {
    let header_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    header_box.set_hexpand(true);

    let title = gtk4::Label::new(Some(&trans("control.title")));
    title.add_css_class("control-center-title");
    title.set_xalign(0.0);
    title.set_hexpand(true);

    let btn_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    btn_box.set_halign(gtk4::Align::End);

    let is_dark = is_dark_mode();
    let theme_icon_name = if is_dark { "dark-mode" } else { "brightness" };
    let theme_tooltip = trans("control.dark_mode").replace('\n', " ");

    let theme_btn = create_icon_button(IconButtonContext {
        icon_name: theme_icon_name,
        size: 16,
        classes: &["circle-btn"],
        tooltip: Some(&theme_tooltip),
        on_click: || {},
    });
    let theme_btn_click = theme_btn.clone();
    theme_btn.connect_clicked(move |_| {
        let new_mode = !is_dark_mode();
        set_dark_mode(new_mode);
        let name = if new_mode { "dark-mode" } else { "brightness" };
        let new_icon = get_icon(name, 16);
        theme_btn_click.set_child(Some(&new_icon));
    });

    let settings_commands = commands.clone();
    let settings_btn = create_icon_button(IconButtonContext {
        icon_name: "settings",
        size: 16,
        classes: &["circle-btn"],
        tooltip: Some(&trans("control.settings")),
        on_click: move || {
            settings_commands.launch_settings_app();
        },
    });

    btn_box.append(&theme_btn);
    btn_box.append(&settings_btn);

    header_box.append(&title);
    header_box.append(&btn_box);

    header_box
}
