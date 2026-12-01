use gtk4::prelude::*;

const NAV_ICONS: [&str; 11] = [
    "user",
    "wifi",
    "display",
    "shield",
    "settings",
    "folder-documents",
    "night-light",
    "battery",
    "view-grid",
    "blur",
    "performance",
];

pub(crate) fn build_sidebar() -> gtk4::Widget {
    let dock = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    dock.add_css_class("settings-dock");
    dock.set_valign(gtk4::Align::Fill);

    for (index, icon) in NAV_ICONS.iter().enumerate() {
        let button = gtk4::Button::new();
        button.set_child(Some(&ui_kit::get_icon(icon, 20)));
        button.add_css_class("settings-dock-button");
        if *icon == "settings" {
            button.add_css_class("settings-dock-button-active");
        }
        button.set_can_focus(index == 4);
        dock.append(&button);
    }

    let spacer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    dock.append(&spacer);

    let info = gtk4::Button::new();
    info.set_child(Some(&ui_kit::get_icon("info", 20)));
    info.add_css_class("settings-dock-button");
    dock.append(&info);

    dock.upcast()
}
