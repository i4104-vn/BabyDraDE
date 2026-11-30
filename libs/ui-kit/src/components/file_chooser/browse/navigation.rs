use crate::components::file_chooser::state::{
    load_rows, DialogState, NavigateSlot, Navigator, RenderSlot,
};

use gtk4::prelude::*;
use gtk4::{Box, Button, Label, ListBox};

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use super::format::breadcrumb_segments;

pub(crate) fn create_navigator(
    state: &Rc<RefCell<DialogState>>,
    render: &RenderSlot,
    nav_slot: &NavigateSlot,
    sidebar_buttons: &Rc<RefCell<Vec<(PathBuf, Button)>>>,
    breadcrumbs: &Box,
    btn_back: &Button,
    btn_forward: &Button,
    path_entry: &gtk4::Entry,
) -> Navigator {
    let state = state.clone();
    let render = render.clone();
    let nav_slot = nav_slot.clone();
    let sidebar_buttons = sidebar_buttons.clone();
    let breadcrumbs = breadcrumbs.clone();
    let btn_back = btn_back.clone();
    let btn_forward = btn_forward.clone();
    let path_entry = path_entry.clone();

    Rc::new(move |target: PathBuf, record_history: bool| {
        if !target.is_dir() {
            return;
        }
        if record_history {
            let previous = state.borrow().current.clone();
            if previous != target {
                let mut borrowed = state.borrow_mut();
                borrowed.back.push(previous);
                borrowed.forward.clear();
            }
        }
        {
            let mut borrowed = state.borrow_mut();
            borrowed.current = target.clone();
            borrowed.selected.clear();
            borrowed.rows = load_rows(&target);
        }
        path_entry.set_text(&target.to_string_lossy());
        btn_back.set_sensitive(!state.borrow().back.is_empty());
        btn_forward.set_sensitive(!state.borrow().forward.is_empty());

        for (path, button) in sidebar_buttons.borrow().iter() {
            if *path == target {
                button.add_css_class("active-nav");
            } else {
                button.remove_css_class("active-nav");
            }
        }

        while let Some(child) = breadcrumbs.first_child() {
            breadcrumbs.remove(&child);
        }
        for (index, (name, path)) in breadcrumb_segments(&target).into_iter().enumerate() {
            if index > 0 {
                let sep = Label::new(Some("›"));
                sep.add_css_class("file-chooser-breadcrumb-sep");
                breadcrumbs.append(&sep);
            }
            let button = Button::with_label(&name);
            button.add_css_class("file-chooser-breadcrumb-btn");
            button.add_css_class("flat");
            button.set_cursor_from_name(Some("pointer"));
            let nav_slot = nav_slot.clone();
            button.connect_clicked(move |_| {
                if let Some(navigate) = nav_slot.borrow().as_ref() {
                    navigate(path.clone(), true);
                }
            });
            breadcrumbs.append(&button);
        }

        if let Some(renderer) = render.borrow().as_ref() {
            renderer();
        }
    })
}

pub(crate) fn wire_list_selection(
    list: &ListBox,
    state: &Rc<RefCell<DialogState>>,
    name_entry: &gtk4::Entry,
) {
    let state = state.clone();
    let name_entry = name_entry.clone();
    list.connect_row_selected(move |list, _| {
        let selected: Vec<PathBuf> = list
            .selected_rows()
            .iter()
            .filter_map(|row| {
                state
                    .borrow()
                    .displayed
                    .get(row.index() as usize)
                    .map(|entry| entry.path.clone())
            })
            .collect();
        state.borrow_mut().selected = selected.clone();
        if let Some(name) = selected.first().and_then(|path| path.file_name()) {
            name_entry.set_text(&name.to_string_lossy());
        }
    });
}
