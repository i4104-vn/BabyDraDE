use std::rc::Rc;

use gtk4::prelude::*;

pub(crate) struct NavItem {
    pub(crate) id: &'static str,
    pub(crate) icon: &'static str,
    pub(crate) label: &'static str,
}

pub(crate) const DEFAULT_TAB: &str = "general";

const PRIMARY_NAV_ITEMS: &[NavItem] = &[
    NavItem {
        id: "account",
        icon: "user",
        label: "Account",
    },
    NavItem {
        id: "network",
        icon: "wifi",
        label: "Network",
    },
    NavItem {
        id: "display",
        icon: "display",
        label: "Display",
    },
    NavItem {
        id: "privacy",
        icon: "shield",
        label: "Privacy",
    },
    NavItem {
        id: "general",
        icon: "settings",
        label: "General",
    },
    NavItem {
        id: "clipboard",
        icon: "folder-documents",
        label: "Clipboard",
    },
    NavItem {
        id: "night_light",
        icon: "night-light",
        label: "Night Light",
    },
    NavItem {
        id: "power",
        icon: "battery",
        label: "Power",
    },
    NavItem {
        id: "apps",
        icon: "view-grid",
        label: "Apps",
    },
    NavItem {
        id: "appearance",
        icon: "blur",
        label: "Appearance",
    },
    NavItem {
        id: "sound",
        icon: "performance",
        label: "Sound Effects",
    },
];

const ABOUT_NAV_ITEM: NavItem = NavItem {
    id: "about",
    icon: "info",
    label: "About & Hardware",
};

pub(crate) fn build_sidebar(initial_tab: &str, on_select: Rc<dyn Fn(&str)>) -> gtk4::Widget {
    let dock = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    dock.add_css_class("settings-dock");
    dock.set_valign(gtk4::Align::Fill);

    let mut buttons = Vec::with_capacity(PRIMARY_NAV_ITEMS.len() + 1);

    for item in PRIMARY_NAV_ITEMS {
        let button = make_nav_button(item, item.id == initial_tab);
        dock.append(&button);
        buttons.push((item.id, button));
    }

    let spacer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    dock.append(&spacer);

    let about_button = make_nav_button(&ABOUT_NAV_ITEM, ABOUT_NAV_ITEM.id == initial_tab);
    dock.append(&about_button);
    buttons.push((ABOUT_NAV_ITEM.id, about_button));

    let buttons = Rc::new(buttons);
    for &(id, ref button) in buttons.iter() {
        let buttons = Rc::clone(&buttons);
        let on_select = Rc::clone(&on_select);
        button.connect_clicked(move |_| {
            set_active_button(&buttons, id);
            on_select(id);
        });
    }

    dock.upcast()
}

fn make_nav_button(item: &NavItem, is_active: bool) -> gtk4::Button {
    let button = gtk4::Button::new();
    button.set_child(Some(&ui_kit::get_icon(item.icon, 20)));
    button.set_tooltip_text(Some(item.label));
    button.add_css_class("settings-dock-button");
    if is_active {
        button.add_css_class("settings-dock-button-active");
    }
    button.set_can_focus(is_active);
    button
}

fn set_active_button(buttons: &[(&'static str, gtk4::Button)], active_id: &str) {
    for &(id, ref button) in buttons {
        if id == active_id {
            button.add_css_class("settings-dock-button-active");
            button.set_can_focus(true);
        } else {
            button.remove_css_class("settings-dock-button-active");
            button.set_can_focus(false);
        }
    }
}
