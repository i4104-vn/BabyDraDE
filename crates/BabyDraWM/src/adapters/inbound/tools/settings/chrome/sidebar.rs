use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) struct NavItem {
    pub id: &'static str,
    pub label: &'static str,
    pub color: &'static str,
    pub kind: IconKind,
}

#[derive(Clone, Copy)]
pub(crate) enum IconKind {
    Wifi,
    Bluetooth,
    Shield,
    Gear,
    Document,
    Monitor,
    WallpaperOrb,
    Battery,
    Grid,
    InfoCircle,
}

pub(crate) const DEFAULT_TAB: &str = "about";

pub(crate) const GROUP_CONNECTIVITY: [NavItem; 5] = [
    NavItem {
        id: "wifi",
        label: "Wi-Fi",
        color: "#2563EB",
        kind: IconKind::Wifi,
    },
    NavItem {
        id: "bluetooth",
        label: "Bluetooth",
        color: "#9CA3AF",
        kind: IconKind::Bluetooth,
    },
    NavItem {
        id: "vpn",
        label: "VPN & Privacy",
        color: "#9CA3AF",
        kind: IconKind::Shield,
    },
    NavItem {
        id: "certificates",
        label: "CA Certificates",
        color: "#EAB308",
        kind: IconKind::Gear,
    },
    NavItem {
        id: "hosts",
        label: "Hosts File",
        color: "#10B981",
        kind: IconKind::Document,
    },
];

pub(crate) const GROUP_DISPLAY_POWER: [NavItem; 3] = [
    NavItem {
        id: "display",
        label: "Display",
        color: "#0EA5E9",
        kind: IconKind::Monitor,
    },
    NavItem {
        id: "appearance",
        label: "Appearance",
        color: "#EC4899",
        kind: IconKind::WallpaperOrb,
    },
    NavItem {
        id: "power",
        label: "Power",
        color: "#22C55E",
        kind: IconKind::Battery,
    },
];

pub(crate) const GROUP_SYSTEM: [NavItem; 4] = [
    NavItem {
        id: "startup",
        label: "Startup Applications",
        color: "#6366F1",
        kind: IconKind::Gear,
    },
    NavItem {
        id: "apps",
        label: "Installed Apps",
        color: "#A855F7",
        kind: IconKind::Grid,
    },
    NavItem {
        id: "env",
        label: "Environment Variables",
        color: "#06B6D4",
        kind: IconKind::Gear,
    },
    NavItem {
        id: "keybinds",
        label: "Keybinds",
        color: "#F97316",
        kind: IconKind::Gear,
    },
];

pub(crate) const ABOUT_NAV_ITEM: NavItem = NavItem {
    id: "about",
    label: "About System",
    color: "#3B82F6",
    kind: IconKind::InfoCircle,
};

fn build_nav_icon(kind: IconKind, color: &str) -> gtk4::Image {
    let svg = match kind {
        IconKind::Wifi => format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
                r##"viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2.2" "##,
                r##"stroke-linecap="round" stroke-linejoin="round">"##,
                r##"<path d="M5 12.55a11 11 0 0 1 14.08 0"/>"##,
                r##"<path d="M1.42 9a16 16 0 0 1 21.16 0"/>"##,
                r##"<path d="M8.53 16.11a6 6 0 0 1 6.95 0"/>"##,
                r##"<circle cx="12" cy="20" r="1.2" fill="{color}" stroke="none"/></svg>"##,
            ),
            color = color,
        ),
        IconKind::Bluetooth => format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
                r##"viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2.1" "##,
                r##"stroke-linecap="round" stroke-linejoin="round">"##,
                r##"<path d="m7 7 10 10-5 5V2l5 5L7 17"/></svg>"##,
            ),
            color = color,
        ),
        IconKind::Shield => format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
                r##"viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2.1" "##,
                r##"stroke-linecap="round" stroke-linejoin="round">"##,
                r##"<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>"##,
            ),
            color = color,
        ),
        IconKind::Gear => format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
                r##"viewBox="0 0 24 24" fill="{color}"><path d="M19.14 12.94a7.43 7.43 "##,
                r##"0 0 0 .05-.94c0-.32-.02-.63-.05-.94l2.03-1.58a.49.49 0 0 0 .12-.61"##,
                r##"l-1.92-3.32a.49.49 0 0 0-.59-.22l-2.39.96a7.14 7.14 0 0 0-1.62-.94"##,
                r##"l-.36-2.54a.48.48 0 0 0-.48-.41h-3.84a.48.48 0 0 0-.48.41l-.36 2.54"##,
                r##"c-.59.24-1.13.57-1.62.94l-2.39-.96a.49.49 0 0 0-.59.22L2.74 8.87"##,
                r##"a.48.48 0 0 0 .12.61l2.03 1.58c-.03.31-.05.62-.05.94s.02.63.05.94"##,
                r##"l-2.03 1.58a.49.49 0 0 0-.12.61l1.92 3.32c.12.22.37.29.59.22"##,
                r##"l2.39-.96c.5.38 1.03.7 1.62.94l.36 2.54c.05.24.26.41.48.41h3.84"##,
                r##"c.24 0 .44-.17.48-.41l.36-2.54c.59-.24 1.13-.56 1.62-.94l2.39.96"##,
                r##"c.22.08.47 0 .59-.22l1.92-3.32a.48.48 0 0 0-.12-.61l-2.01-1.58z"##,
                r##"M12 15.6A3.6 3.6 0 1 1 12 8.4a3.6 3.6 0 0 1 0 7.2z"/></svg>"##,
            ),
            color = color,
        ),
        IconKind::Document => format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
                r##"viewBox="0 0 24 24" fill="{color}"><path d="M14 2H6a2 2 0 0 0-2 2v16"##,
                r##"a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8l-6-6zm-1 2 5 5h-5V4zM8 13h8v2H8v-2z"##,
                r##"m0 4h5v2H8v-2z"/></svg>"##,
            ),
            color = color,
        ),
        IconKind::Monitor => format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
                r##"viewBox="0 0 24 24" fill="{color}"><rect x="2" y="3" width="20" "##,
                r##"height="14" rx="2.5"/><path d="M8 21h8M12 17v4" stroke="{color}" "##,
                r##"stroke-width="2.2" stroke-linecap="round"/></svg>"##,
            ),
            color = color,
        ),
        IconKind::WallpaperOrb => String::from(concat!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
            r##"viewBox="0 0 24 24"><defs><linearGradient id="wp" x1="0" y1="0" "##,
            r##"x2="1" y2="1"><stop offset="0%" stop-color="#94A3B8"/>"##,
            r##"<stop offset="55%" stop-color="#475569"/>"##,
            r##"<stop offset="100%" stop-color="#0F172A"/></linearGradient></defs>"##,
            r##"<circle cx="12" cy="12" r="10" fill="url(#wp)" "##,
            r##"stroke="rgba(255,255,255,0.28)" stroke-width="1.5"/></svg>"##,
        )),
        IconKind::Battery => format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
                r##"viewBox="0 0 24 24"><rect x="2" y="6" width="18" height="12" rx="3" "##,
                r##"fill="none" stroke="#E5E7EB" stroke-width="1.8"/><rect x="4" y="8" "##,
                r##"width="14" height="8" rx="1.5" fill="{color}"/><path d="M21 10v4" "##,
                r##"stroke="#E5E7EB" stroke-width="2" stroke-linecap="round"/>"##,
                r##"<path d="M11.5 9.2 9.2 12.4h2.1l-.8 2.4 2.3-3.2h-2.1l.8-2.4z" "##,
                r##"fill="#FFFFFF"/></svg>"##,
            ),
            color = color,
        ),
        IconKind::Grid => format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
                r##"viewBox="0 0 24 24" fill="{color}"><rect x="3" y="3" width="8" "##,
                r##"height="8" rx="2"/><rect x="13" y="3" width="8" height="8" rx="2"/>"##,
                r##"<rect x="3" y="13" width="8" height="8" rx="2"/>"##,
                r##"<rect x="13" y="13" width="8" height="8" rx="2"/></svg>"##,
            ),
            color = color,
        ),
        IconKind::InfoCircle => format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" "##,
                r##"viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" fill="{color}"/>"##,
                r##"<rect x="11" y="10.5" width="2" height="6.5" rx="1" fill="#121214"/>"##,
                r##"<circle cx="12" cy="7.5" r="1.2" fill="#121214"/></svg>"##,
            ),
            color = color,
        ),
    };
    ui_kit::icons::get_icon_from_svg(&svg, 22)
}

fn add_separator(dock: &gtk4::Box) {
    let sep = gtk4::Separator::new(gtk4::Orientation::Horizontal);
    sep.set_margin_top(4);
    sep.set_margin_bottom(4);
    sep.set_margin_start(8);
    sep.set_margin_end(8);
    dock.append(&sep);
}

pub(crate) fn build_sidebar(initial_tab: &str, on_select: Rc<dyn Fn(&str)>) -> gtk4::Widget {
    let dock = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    dock.add_css_class("settings-dock");
    dock.set_valign(gtk4::Align::Fill);

    let logo = ui_kit::get_logo_png(34);
    logo.set_halign(gtk4::Align::Center);
    logo.set_margin_top(4);
    logo.set_margin_bottom(4);
    dock.append(&logo);
    add_separator(&dock);

    let buttons: Rc<RefCell<Vec<(&'static str, gtk4::Button)>>> = Rc::new(RefCell::new(Vec::new()));

    let append_group = |items: &[NavItem]| {
        for item in items {
            let btn = make_nav_button(item, initial_tab, &buttons, &on_select);
            dock.append(&btn);
        }
    };

    append_group(&GROUP_CONNECTIVITY);
    add_separator(&dock);
    append_group(&GROUP_DISPLAY_POWER);
    add_separator(&dock);
    append_group(&GROUP_SYSTEM);

    let spacer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    dock.append(&spacer);

    add_separator(&dock);
    let about_btn = make_nav_button(&ABOUT_NAV_ITEM, initial_tab, &buttons, &on_select);
    dock.append(&about_btn);

    dock.upcast()
}

fn make_nav_button(
    item: &NavItem,
    initial_tab: &str,
    buttons: &Rc<RefCell<Vec<(&'static str, gtk4::Button)>>>,
    on_select: &Rc<dyn Fn(&str)>,
) -> gtk4::Overlay {
    let button = gtk4::Button::new();
    button.set_child(Some(&build_nav_icon(item.kind, item.color)));
    button.add_css_class("settings-dock-button");
    button.set_tooltip_text(Some(item.label));
    let is_active = item.id == initial_tab;
    if is_active {
        button.add_css_class("settings-dock-button-active");
    }
    button.set_can_focus(is_active);

    buttons.borrow_mut().push((item.id, button.clone()));

    let id = item.id;
    let buttons_c = Rc::clone(buttons);
    let on_select_c = Rc::clone(on_select);
    button.connect_clicked(move |_| {
        for (btn_id, btn) in buttons_c.borrow().iter() {
            let active = *btn_id == id;
            if active {
                btn.add_css_class("settings-dock-button-active");
            } else {
                btn.remove_css_class("settings-dock-button-active");
            }
            btn.set_can_focus(active);
        }
        on_select_c(id);
    });

    ui_kit::components::wrap_with_spotlight(&button, 14.0)
}
