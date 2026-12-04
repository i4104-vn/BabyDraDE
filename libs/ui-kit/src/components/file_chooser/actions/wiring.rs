use crate::components::file_chooser::state::{
    confirm_paths, CallbackSlot, DialogState, Navigator, RenderSlot,
};
use crate::trans;

use gtk4::gdk::Key;
use gtk4::prelude::*;
use gtk4::{EventControllerKey, Window};

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use super::toolbar::{BottomWidgets, HeaderWidgets, NavWidgets};

pub(crate) fn wire_confirm_cancel(
    window: &Window,
    state: &Rc<RefCell<DialogState>>,
    callback: &CallbackSlot,
    header: &HeaderWidgets,
    bottom: &BottomWidgets,
    path_entry: &gtk4::Entry,
    navigate_to: &Navigator,
) {
    let do_confirm: Rc<dyn Fn()> = {
        let state = state.clone();
        let name_entry = bottom.name_entry.clone();
        let callback = callback.clone();
        let window = window.clone();
        Rc::new(move || {
            let typed = name_entry.text().trim().to_string();
            let paths = confirm_paths(&state, &typed);
            if paths.is_empty() {
                return;
            }
            if let Some(done) = callback.borrow_mut().take() {
                done(Some(paths));
            }
            window.close();
        })
    };
    let cancel_once: Rc<dyn Fn()> = {
        let callback = callback.clone();
        Rc::new(move || {
            if let Some(done) = callback.borrow_mut().take() {
                done(None);
            }
        })
    };
    let do_cancel: Rc<dyn Fn()> = {
        let cancel_once = cancel_once.clone();
        let window = window.clone();
        Rc::new(move || {
            cancel_once();
            window.close();
        })
    };

    for button in [&header.btn_confirm, &bottom.btn_confirm] {
        let confirm = do_confirm.clone();
        button.connect_clicked(move |_| confirm());
    }
    for button in [&header.btn_cancel, &bottom.btn_cancel] {
        let cancel = do_cancel.clone();
        button.connect_clicked(move |_| cancel());
    }
    let confirm = do_confirm.clone();
    bottom.name_entry.connect_activate(move |_| confirm());

    let navigate = navigate_to.clone();
    path_entry.connect_activate(move |entry| {
        navigate(PathBuf::from(entry.text().to_string()), true);
    });

    let keys = EventControllerKey::new();
    let key_cancel = do_cancel;
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == Key::Escape {
            key_cancel();
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    window.add_controller(keys);

    window.connect_close_request(move |_| {
        cancel_once();
        gtk4::glib::Propagation::Proceed
    });
}

pub(crate) fn wire_toolbar(
    window: &Window,
    state: &Rc<RefCell<DialogState>>,
    render: &RenderSlot,
    navigate_to: &Navigator,
    nav: &NavWidgets,
    filter_dropdown: &gtk4::DropDown,
) {
    {
        let state = state.clone();
        let navigate = navigate_to.clone();
        nav.btn_back.connect_clicked(move |_| {
            let Some(prev) = state.borrow_mut().back.pop() else {
                return;
            };
            let current = state.borrow().current.clone();
            state.borrow_mut().forward.push(current);
            navigate(prev, false);
        });
    }
    {
        let state = state.clone();
        let navigate = navigate_to.clone();
        nav.btn_forward.connect_clicked(move |_| {
            let Some(next) = state.borrow_mut().forward.pop() else {
                return;
            };
            let current = state.borrow().current.clone();
            state.borrow_mut().back.push(current);
            navigate(next, false);
        });
    }
    {
        let state = state.clone();
        let navigate = navigate_to.clone();
        nav.btn_up.connect_clicked(move |_| {
            if let Some(parent) = state.borrow().current.parent() {
                navigate(parent.to_path_buf(), true);
            }
        });
    }
    {
        let state = state.clone();
        let render = render.clone();
        nav.search_entry.connect_changed(move |entry| {
            state.borrow_mut().query = entry.text().to_string();
            if let Some(renderer) = render.borrow().as_ref() {
                renderer();
            }
        });
    }
    {
        let state = state.clone();
        let render = render.clone();
        nav.btn_hidden.connect_clicked(move |_| {
            let current = state.borrow().show_hidden;
            state.borrow_mut().show_hidden = !current;
            if let Some(renderer) = render.borrow().as_ref() {
                renderer();
            }
        });
    }
    {
        let state = state.clone();
        let render = render.clone();
        let keys = EventControllerKey::new();
        keys.connect_key_pressed(move |_, key, _, modifier| {
            if modifier.contains(gtk4::gdk::ModifierType::CONTROL_MASK)
                && (key == Key::h || key == Key::H)
            {
                let current = state.borrow().show_hidden;
                state.borrow_mut().show_hidden = !current;
                if let Some(renderer) = render.borrow().as_ref() {
                    renderer();
                }
                return gtk4::glib::Propagation::Stop;
            }
            gtk4::glib::Propagation::Proceed
        });
        window.add_controller(keys);
    }
    {
        let state = state.clone();
        let navigate = navigate_to.clone();
        nav.btn_new_folder.connect_clicked(move |_| {
            let directory = state.borrow().current.clone();
            let base = trans("file_dialog.new_folder_title");
            let mut name = base.clone();
            let mut count = 1;
            while directory.join(&name).exists() {
                count += 1;
                name = format!("{base} {count}");
            }
            if std::fs::create_dir(directory.join(&name)).is_ok() {
                navigate(directory.join(&name), true);
            }
        });
    }
    {
        let state = state.clone();
        let render = render.clone();
        filter_dropdown.connect_selected_notify(move |dropdown| {
            state.borrow_mut().filter_index = Some(dropdown.selected() as usize);
            if let Some(renderer) = render.borrow().as_ref() {
                renderer();
            }
        });
    }
}
