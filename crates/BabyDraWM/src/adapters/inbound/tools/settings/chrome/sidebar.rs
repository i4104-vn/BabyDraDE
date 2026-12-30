use super::icons::build_nav_icon;
pub(crate) use common::constants::tools::{
    SettingsNavItem as NavItem, ABOUT_NAV_ITEM, GROUP_CONNECTIVITY, GROUP_DISPLAY_POWER,
    GROUP_SYSTEM, SETTINGS_DEFAULT_TAB as DEFAULT_TAB,
};
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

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
