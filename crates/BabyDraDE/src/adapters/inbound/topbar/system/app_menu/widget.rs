use super::dbus::{clear_menubar, trigger_dbus_menu_discovery};
use super::identity::{app_identity, has_stable_identity};
use super::menu::show_window_action_menu;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use common::constants::topbar::APP_MENU_MAX_DISCOVERY_RETRIES;
use common::protocol::ActiveWindowInfo;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Box, Button, GestureClick, Label, Orientation};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use ui_kit::VerticalSeparator;

pub struct AppMenu {
    container: Box,
}

impl AppMenu {
    pub fn new(
        initial_info: Option<ActiveWindowInfo>,
        initial_name: &str,
        reader: Arc<dyn TopbarReadPort>,
        commands: Arc<dyn TopbarCommandPort>,
    ) -> Self {
        let container = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(4)
            .valign(gtk4::Align::Center)
            .build();

        let initial_info = initial_info.unwrap_or_default();
        let has_active_window = !initial_info.is_empty();
        container.set_visible(has_active_window);

        let initial_name = if has_active_window {
            initial_name.to_string()
        } else {
            String::new()
        };

        let current_app_info = Rc::new(RefCell::new(initial_info));
        let current_service = Rc::new(RefCell::new(None::<String>));
        let current_menu_path = Rc::new(RefCell::new(None::<String>));
        let generation = Rc::new(RefCell::new(0u64));

        let app_title_btn = Button::builder()
            .css_classes(["app-title-btn", "func-btn"])
            .build();

        if let Some(cursor) = gtk4::gdk::Cursor::from_name("pointer", None) {
            app_title_btn.set_cursor(Some(&cursor));
        }

        let app_title_icon = gtk4::Image::new();
        app_title_icon.set_pixel_size(16);
        app_title_icon.add_css_class("app-title-icon");
        if has_active_window {
            let initial = current_app_info.borrow();
            update_app_icon(
                &app_title_icon,
                &initial.app_id,
                &initial.title,
                initial.process_id,
            );
        }

        let app_title_label = Label::builder()
            .label(&initial_name)
            .css_classes(["app-title"])
            .build();

        let app_title_content = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(6)
            .valign(gtk4::Align::Center)
            .build();
        app_title_content.append(&app_title_icon);
        app_title_content.append(&app_title_label);
        app_title_btn.set_child(Some(&app_title_content));
        container.append(&app_title_btn);

        let sep = VerticalSeparator::new();
        sep.widget().set_label("|");
        sep.widget().add_css_class("app-menu-sep");
        sep.widget().set_visible(false);
        container.append(sep.widget());

        let app_info_click = current_app_info.clone();
        let title_btn_ref = app_title_btn.clone();
        let reader_for_action = reader.clone();
        let commands_for_action = commands.clone();
        let title_context_click = GestureClick::new();
        title_context_click.set_button(3);
        title_context_click.connect_pressed(move |_, _, _, _| {
            let info = app_info_click.borrow().clone();
            show_window_action_menu(
                &title_btn_ref,
                &info,
                reader_for_action.clone(),
                commands_for_action.clone(),
            );
        });
        app_title_btn.add_controller(title_context_click);

        let menubar_box = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(2)
            .valign(gtk4::Align::Center)
            .build();
        container.append(&menubar_box);

        let sep_sync = sep.widget().clone();
        let container_poll = container.clone();
        let app_info_poll = current_app_info.clone();
        let icon_poll = app_title_icon.clone();
        let label_poll = app_title_label.clone();
        let menubar_poll = menubar_box.clone();
        let service_poll = current_service.clone();
        let path_poll = current_menu_path.clone();
        let gen_poll = generation.clone();
        let last_discovery = Rc::new(RefCell::new(None::<Instant>));
        let last_discovery_poll = last_discovery.clone();
        let discovery_retries = Rc::new(Cell::new(0_u8));
        let discovery_retries_poll = discovery_retries.clone();
        let reader_poll = reader.clone();
        let commands_poll = commands.clone();

        {
            let info = app_info_poll.borrow().clone();
            if !info.is_empty() {
                trigger_dbus_menu_discovery(
                    &info.app_id,
                    info.process_id,
                    0,
                    gen_poll.clone(),
                    menubar_poll.clone(),
                    sep_sync.clone(),
                    service_poll.clone(),
                    path_poll.clone(),
                    reader.clone(),
                    commands.clone(),
                );
                *last_discovery.borrow_mut() = Some(Instant::now());
            }
        }

        glib::timeout_add_local(Duration::from_millis(150), move || {
            let latest = reader_poll.active_window().unwrap_or_default();
            let previous = app_info_poll.borrow().clone();
            let identity_changed = app_identity(&previous) != app_identity(&latest);
            let title_changed = previous.title != latest.title;

            let has_app = !latest.is_empty();
            let discovery_retry_due = has_app
                && !identity_changed
                && service_poll.borrow().is_none()
                && discovery_retries_poll.get() < APP_MENU_MAX_DISCOVERY_RETRIES
                && last_discovery_poll
                    .borrow()
                    .is_none_or(|attempt| attempt.elapsed() >= Duration::from_secs(1));

            if identity_changed {
                *app_info_poll.borrow_mut() = latest.clone();
                container_poll.set_visible(has_app);
                discovery_retries_poll.set(0);

                let next_gen = *gen_poll.borrow() + 1;
                *gen_poll.borrow_mut() = next_gen;
                clear_menubar(&menubar_poll, &service_poll, &path_poll);
                sep_sync.set_visible(false);

                if has_app {
                    let display_name = reader_poll.app_display_name(&latest);
                    update_app_icon(&icon_poll, &latest.app_id, &latest.title, latest.process_id);
                    label_poll.set_label(&display_name);
                    trigger_dbus_menu_discovery(
                        &latest.app_id,
                        latest.process_id,
                        next_gen,
                        gen_poll.clone(),
                        menubar_poll.clone(),
                        sep_sync.clone(),
                        service_poll.clone(),
                        path_poll.clone(),
                        reader_poll.clone(),
                        commands_poll.clone(),
                    );
                    *last_discovery_poll.borrow_mut() = Some(Instant::now());
                } else {
                    label_poll.set_label("");
                    *last_discovery_poll.borrow_mut() = None;
                }
            } else if title_changed {
                *app_info_poll.borrow_mut() = latest.clone();
                if has_app && !has_stable_identity(&latest) {
                    let display_name = reader_poll.app_display_name(&latest);
                    update_app_icon(&icon_poll, &latest.app_id, &latest.title, latest.process_id);
                    label_poll.set_label(&display_name);
                }
            } else if discovery_retry_due {
                discovery_retries_poll.set(discovery_retries_poll.get() + 1);
                let next_gen = *gen_poll.borrow() + 1;
                *gen_poll.borrow_mut() = next_gen;
                trigger_dbus_menu_discovery(
                    &latest.app_id,
                    latest.process_id,
                    next_gen,
                    gen_poll.clone(),
                    menubar_poll.clone(),
                    sep_sync.clone(),
                    service_poll.clone(),
                    path_poll.clone(),
                    reader_poll.clone(),
                    commands_poll.clone(),
                );
                *last_discovery_poll.borrow_mut() = Some(Instant::now());
            }

            glib::ControlFlow::Continue
        });

        Self { container }
    }

    pub fn widget(&self) -> &Box {
        &self.container
    }
}

fn update_app_icon(icon: &gtk4::Image, app_id: &str, title: &str, process_id: Option<u32>) {
    if let Some(gicon) = ui_kit::resolve_app_gicon_for_window_pid(app_id, title, process_id) {
        icon.set_from_gicon(&gicon);
        icon.set_pixel_size(16);
        return;
    }
    icon.set_icon_name(Some("application-x-executable"));
    icon.set_pixel_size(16);
}
