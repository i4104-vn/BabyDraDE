use services::filedialog::{FileDialogMode, FileDialogOptions};

use gtk4::prelude::*;
use gtk4::{
    Application, Box, ListBox, Orientation, PolicyType, ScrolledWindow, SelectionMode, Window,
};

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use super::actions::toolbar::{build_bottom_bar, build_header, build_nav_row};
use super::actions::wiring::{wire_confirm_cancel, wire_toolbar};
use super::browse::list::create_renderer;
use super::browse::navigation::{create_navigator, wire_list_selection};
use super::browse::sidebar::build_sidebar;
use super::state::{CallbackSlot, DialogState, NavigateSlot, RenderSlot};

/// Presents a modal file chooser and reports the selected paths through `on_selected`.
pub fn show(
    parent: Option<&Window>,
    options: FileDialogOptions,
    on_selected: impl Fn(Option<Vec<PathBuf>>) + 'static,
) {
    let initial = options
        .initial_folder
        .clone()
        .filter(|path| path.is_dir())
        .unwrap_or_else(gtk4::glib::home_dir);

    let state = Rc::new(RefCell::new(DialogState {
        filter_index: options.default_filter_index,
        show_hidden: options.show_hidden,
        options,
        current: initial,
        back: Vec::new(),
        forward: Vec::new(),
        selected: Vec::new(),
        rows: Vec::new(),
        displayed: Vec::new(),
        query: String::new(),
    }));
    let callback: CallbackSlot = Rc::new(RefCell::new(Some(std::boxed::Box::new(on_selected))));

    let window = Window::new();
    if let Some(app) =
        gtk4::gio::Application::default().and_then(|app| app.downcast::<Application>().ok())
    {
        window.set_application(Some(&app));
    }
    window.set_title(Some(&state.borrow().options.title));
    window.set_default_size(880, 560);
    window.add_css_class("file-chooser-window");
    window.add_css_class("explore-dialog");
    if let Some(parent) = parent {
        window.set_transient_for(Some(parent));
        window.set_modal(true);
    }

    let root = Box::new(Orientation::Vertical, 0);
    window.set_child(Some(&root));

    let header = build_header(&state.borrow().options);
    let nav = build_nav_row();
    let (sidebar_scroll, sidebar_buttons) = build_sidebar();
    let bottom = build_bottom_bar(&state.borrow().options, state.borrow().filter_index);

    let content_scroll = ScrolledWindow::new();
    content_scroll.set_policy(PolicyType::Automatic, PolicyType::Automatic);
    content_scroll.add_css_class("file-chooser-content-scroll");
    content_scroll.set_hexpand(true);
    content_scroll.set_vexpand(true);
    let list = ListBox::new();
    list.add_css_class("file-chooser-list");
    list.set_selection_mode(match state.borrow().options.mode {
        FileDialogMode::OpenMultipleFiles => SelectionMode::Multiple,
        _ => SelectionMode::Single,
    });
    content_scroll.set_child(Some(&list));

    let split = Box::new(Orientation::Horizontal, 0);
    split.set_vexpand(true);
    split.set_hexpand(true);
    split.append(&sidebar_scroll);
    split.append(&content_scroll);

    root.append(&header.root);
    root.append(&nav.root);
    root.append(&split);
    root.append(&bottom.root);

    let render: RenderSlot = Rc::new(RefCell::new(None));
    let nav_slot: NavigateSlot = Rc::new(RefCell::new(None));
    let navigate_to = create_navigator(
        &state,
        &render,
        &nav_slot,
        &sidebar_buttons,
        &nav.breadcrumbs,
        &nav.btn_back,
        &nav.btn_forward,
        &nav.path_entry,
    );
    *nav_slot.borrow_mut() = Some(navigate_to.clone());

    for (path, button) in sidebar_buttons.borrow().iter() {
        let path = path.clone();
        let navigate = navigate_to.clone();
        button.connect_clicked(move |_| navigate(path.clone(), true));
    }

    let renderer = create_renderer(&state, &list, &navigate_to, &window, &callback);
    *render.borrow_mut() = Some(renderer);

    wire_list_selection(&list, &state, &bottom.name_entry);
    wire_confirm_cancel(
        &window,
        &state,
        &callback,
        &header,
        &bottom,
        &nav.path_entry,
        &navigate_to,
    );
    wire_toolbar(
        &window,
        &state,
        &render,
        &navigate_to,
        &nav,
        &bottom.filter_dropdown,
    );

    let initial = state.borrow().current.clone();
    navigate_to(initial, false);
    window.present();
}
