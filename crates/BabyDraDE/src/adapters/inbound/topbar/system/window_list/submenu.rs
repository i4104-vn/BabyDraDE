use super::super::presentation::update_app_icon;
use common::constants::topbar::LAYOUT_HOVER_GRACE;
use common::protocol::ActiveWindowInfo;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Button, Image, Label, Popover};
use std::cell::RefCell;
use std::rc::Rc;
use ui_kit::overlay::context_menu::{build_menu_button, menu_label, menu_row};

struct SubmenuHoverState {
    row_hovered: bool,
    popover_hovered: bool,
    generation: u64,
}

fn schedule_submenu_hide(state: &Rc<RefCell<SubmenuHoverState>>, submenu: &Popover) {
    let generation = {
        let mut state = state.borrow_mut();
        state.generation = state.generation.wrapping_add(1);
        state.generation
    };
    let state = state.clone();
    let submenu = submenu.clone();
    glib::timeout_add_local_once(LAYOUT_HOVER_GRACE, move || {
        let state = state.borrow();
        if state.generation == generation && !state.row_hovered && !state.popover_hovered {
            ui_kit::overlay::popdown_popover_animated(&submenu);
        }
    });
}

fn attach_submenu_hover(row: &Button, submenu: &Popover, submenus: &Rc<RefCell<Vec<Popover>>>) {
    let state = Rc::new(RefCell::new(SubmenuHoverState {
        row_hovered: false,
        popover_hovered: false,
        generation: 0,
    }));

    {
        let state_enter = state.clone();
        let state_leave = state.clone();
        let submenu_enter = submenu.clone();
        let submenu_for_leave = submenu.clone();
        let submenus = submenus.clone();
        let motion = gtk4::EventControllerMotion::new();
        motion.connect_enter(move |_, _, _| {
            {
                let mut state = state_enter.borrow_mut();
                state.row_hovered = true;
                state.generation = state.generation.wrapping_add(1);
            }
            for popover in submenus.borrow().iter() {
                ui_kit::overlay::popdown_popover_animated(popover);
            }
            submenu_enter.popup();
        });
        motion.connect_leave(move |_| {
            state_leave.borrow_mut().row_hovered = false;
            schedule_submenu_hide(&state_leave, &submenu_for_leave);
        });
        row.add_controller(motion);
    }

    {
        let state_enter = state.clone();
        let state_leave = state.clone();
        let submenu_for_leave = submenu.clone();
        let motion = gtk4::EventControllerMotion::new();
        motion.connect_enter(move |_, _, _| {
            let mut state = state_enter.borrow_mut();
            state.popover_hovered = true;
            state.generation = state.generation.wrapping_add(1);
        });
        motion.connect_leave(move |_| {
            state_leave.borrow_mut().popover_hovered = false;
            schedule_submenu_hide(&state_leave, &submenu_for_leave);
        });
        submenu.add_controller(motion);
    }

    {
        let submenu = submenu.clone();
        let submenus = submenus.clone();
        row.connect_clicked(move |_| {
            for popover in submenus.borrow().iter() {
                ui_kit::overlay::popdown_popover_animated(popover);
            }
            submenu.popup();
        });
    }
}

pub(super) fn build_app_row(
    representative: &ActiveWindowInfo,
    name: &str,
    is_current_app: bool,
    submenu: &Popover,
    submenus: &Rc<RefCell<Vec<Popover>>>,
) -> Button {
    let content = menu_row();
    let app_icon = Image::new();
    app_icon.set_valign(gtk4::Align::Center);
    update_app_icon(
        &app_icon,
        &representative.app_id,
        &representative.title,
        representative.process_id,
    );
    content.append(&app_icon);
    let name_label = menu_label(name);
    name_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    name_label.set_hexpand(true);
    if is_current_app {
        let escaped = glib::markup_escape_text(name);
        name_label.set_markup(&format!("<b>{escaped}</b>"));
    }
    content.append(&name_label);
    let chevron = Label::builder()
        .label("›")
        .css_classes(["app-window-chevron"])
        .build();
    chevron.set_valign(gtk4::Align::Center);
    content.append(&chevron);

    let row_button = build_menu_button(content, false, true);
    row_button.set_hexpand(true);
    row_button.set_tooltip_markup(Some(&glib::markup_escape_text(name)));
    attach_submenu_hover(&row_button, submenu, submenus);
    row_button
}
