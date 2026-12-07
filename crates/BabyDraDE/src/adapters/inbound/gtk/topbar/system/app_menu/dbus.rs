use super::render::load_and_render_dbus_menu_internal;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::Box;
use services::system::dbus_menu::find_app_menu_service;
use std::cell::RefCell;
use std::rc::Rc;

pub fn clear_container(container: &Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

pub fn clear_menubar(
    menubar_box: &Box,
    current_service: &Rc<RefCell<Option<String>>>,
    current_menu_path: &Rc<RefCell<Option<String>>>,
) {
    *current_service.borrow_mut() = None;
    *current_menu_path.borrow_mut() = None;
    clear_container(menubar_box);
}

#[allow(clippy::too_many_arguments)]
pub fn trigger_dbus_menu_discovery(
    app_id: &str,
    process_id: Option<u32>,
    gen: u64,
    generation: Rc<RefCell<u64>>,
    menubar_box: Box,
    sep_widget: gtk4::Label,
    service_ref: Rc<RefCell<Option<String>>>,
    path_ref: Rc<RefCell<Option<String>>>,
) {
    let app_id_str = app_id.to_string();
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Option<(String, String)>>(1);

    glib::MainContext::default().spawn_local(async move {
        let Some(service_opt) = rx.recv().await else {
            return;
        };
        if *generation.borrow() == gen {
            if let Some((service, path)) = service_opt {
                *service_ref.borrow_mut() = Some(service.clone());
                *path_ref.borrow_mut() = Some(path.clone());
                load_and_render_dbus_menu_if_current(
                    &menubar_box,
                    &service,
                    &path,
                    generation.clone(),
                    gen,
                );
            } else {
                clear_menubar(&menubar_box, &service_ref, &path_ref);
            }
            sep_widget.set_visible(menubar_box.first_child().is_some());
        }
    });

    let _ = common::threading::spawn_named("babydra-app-menu-discover", move || {
        let found = find_app_menu_service(&app_id_str, process_id);
        let _ = tx.blocking_send(found);
    });
}

pub fn load_and_render_dbus_menu(menubar_box: &Box, service: &str, path: &str) {
    load_and_render_dbus_menu_internal(menubar_box, service, path, None);
}

fn load_and_render_dbus_menu_if_current(
    menubar_box: &Box,
    service: &str,
    path: &str,
    generation: Rc<RefCell<u64>>,
    expected_generation: u64,
) {
    load_and_render_dbus_menu_internal(
        menubar_box,
        service,
        path,
        Some((generation, expected_generation)),
    );
}
