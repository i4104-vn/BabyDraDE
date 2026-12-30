use super::grouping::{
    app_identity, has_stable_identity, refresh_usage_label, update_app_icon, usage_text,
};
use super::logo_button::LogoButton;
use super::menu::show_window_action_menu;
use super::window_list::fill_windows_list;
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::LeftPillPreload;
use common::constants::topbar::APP_WINDOWS_POPOVER_TOGGLE_GUARD_MS;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Box, Button, GestureClick, Image, Label, Orientation, Popover};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use ui_kit::{PillBox, VerticalSeparator};

pub struct LeftPill {
    container: Box,
}

impl LeftPill {
    pub fn new(
        preload: &LeftPillPreload,
        reader: Arc<dyn TopbarReadPort>,
        power_action: Arc<ExecutePowerActionHandler>,
        commands: Arc<dyn TopbarCommandPort>,
    ) -> Self {
        let container = Box::builder()
            .css_classes(["left-cluster"])
            .orientation(Orientation::Horizontal)
            .spacing(6)
            .valign(gtk4::Align::Center)
            .build();

        let logo_button = LogoButton::new(preload.host_details.clone(), power_action);
        container.append(logo_button.widget());

        let initial_info = preload.active_window.clone().unwrap_or_default();
        let has_active_window = !initial_info.is_empty();
        let initial_name = if has_active_window {
            preload.active_app_name.clone()
        } else {
            String::new()
        };

        let app_pill = PillBox::with_extra_class(0, "left-app-pill");
        let app_box = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(4)
            .valign(gtk4::Align::Center)
            .build();

        let app_title_btn = Button::builder()
            .css_classes(["app-title-btn", "func-btn"])
            .build();
        if let Some(cursor) = gtk4::gdk::Cursor::from_name("pointer", None) {
            app_title_btn.set_cursor(Some(&cursor));
        }

        let app_title_icon = Image::new();
        app_title_icon.set_pixel_size(16);
        app_title_icon.add_css_class("app-title-icon");
        if has_active_window {
            update_app_icon(
                &app_title_icon,
                &initial_info.app_id,
                &initial_info.title,
                initial_info.process_id,
            );
        }

        let app_title_label = Label::builder()
            .label(&initial_name)
            .css_classes(["app-title"])
            .build();
        app_title_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        app_title_label.set_max_width_chars(20);

        let usage_label = Label::builder()
            .label(usage_text(preload.process_usage))
            .css_classes(["app-usage"])
            .build();

        let usage_separator = VerticalSeparator::new();

        let title_box = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(10)
            .valign(gtk4::Align::Center)
            .build();
        title_box.append(&app_title_icon);
        title_box.append(&app_title_label);

        let usage_box = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(4)
            .valign(gtk4::Align::Center)
            .build();
        usage_box.append(usage_separator.widget());
        usage_box.append(&usage_label);
        usage_box.set_visible(preload.process_usage.is_some());

        let app_title_content = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(6)
            .valign(gtk4::Align::Center)
            .build();
        app_title_content.append(&title_box);
        app_title_content.append(&usage_box);
        app_title_btn.set_child(Some(&app_title_content));
        app_box.append(&app_title_btn);

        let current_app_info = Rc::new(RefCell::new(initial_info));
        let app_info_click = current_app_info.clone();

        let windows_popover = Popover::builder()
            .css_classes(["app-windows-popover"])
            .has_arrow(false)
            .autohide(true)
            .position(gtk4::PositionType::Bottom)
            .halign(gtk4::Align::Start)
            .build();
        windows_popover.set_offset(-2, 8);
        windows_popover.set_parent(&app_title_btn);
        ui_kit::overlay::attach_popover_motion(&windows_popover);
        let windows_list = Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(2)
            .css_classes(["app-windows-list"])
            .build();
        windows_popover.set_child(Some(&windows_list));

        let windows_submenus: Rc<RefCell<Vec<Popover>>> = Rc::new(RefCell::new(Vec::new()));
        let popover_closed_at: Rc<RefCell<Option<Instant>>> = Rc::new(RefCell::new(None));
        {
            let closed_at = popover_closed_at.clone();
            let submenus = windows_submenus.clone();
            windows_popover.connect_closed(move |_| {
                *closed_at.borrow_mut() = Some(Instant::now());
                for submenu in submenus.borrow().iter() {
                    submenu.popdown();
                }
                submenus.borrow_mut().clear();
            });
        }
        {
            let popover = windows_popover.clone();
            let list = windows_list.clone();
            let submenus = windows_submenus.clone();
            let closed_at = popover_closed_at.clone();
            let info = current_app_info.clone();
            let reader_click = reader.clone();
            let commands_click = commands.clone();
            app_title_btn.connect_clicked(move |_| {
                if popover.is_visible() && !ui_kit::overlay::is_popover_exiting(&popover) {
                    ui_kit::overlay::popdown_popover_animated(&popover);
                    return;
                }
                let guard_active = closed_at.borrow().is_some_and(|at| {
                    at.elapsed() < Duration::from_millis(APP_WINDOWS_POPOVER_TOGGLE_GUARD_MS)
                });
                if guard_active {
                    *closed_at.borrow_mut() = None;
                    return;
                }
                ui_kit::overlay::context_menu::dismiss_all();
                let current = info.borrow().clone();
                fill_windows_list(
                    &list,
                    &popover,
                    &submenus,
                    &current,
                    &reader_click,
                    &commands_click,
                );
                popover.popup();
            });
        }

        let title_btn_ref = app_title_btn.clone();
        let reader_for_action = reader.clone();
        let commands_for_action = commands.clone();
        let popover_for_menu = windows_popover.clone();
        let title_context_click = GestureClick::new();
        title_context_click.set_button(3);
        title_context_click.connect_pressed(move |_, _, _, _| {
            ui_kit::overlay::popdown_popover_animated(&popover_for_menu);
            let info = app_info_click.borrow().clone();
            show_window_action_menu(
                &title_btn_ref,
                &info,
                reader_for_action.clone(),
                commands_for_action.clone(),
            );
        });
        app_title_btn.add_controller(title_context_click);

        app_pill.append(&app_box);
        container.append(app_pill.widget());

        app_box
            .bind_property("visible", app_pill.widget(), "visible")
            .sync_create()
            .build();
        app_box.set_visible(has_active_window);

        let scroll_commands = commands.clone();
        let commit_commands = commands.clone();
        let scroll_generation = Rc::new(Cell::new(0u64));
        let last_scroll_step = Rc::new(RefCell::new(None::<Instant>));
        let scroll = gtk4::EventControllerScroll::new(gtk4::EventControllerScrollFlags::VERTICAL);
        scroll.connect_scroll(move |_, _dx, dy| {
            if dy == 0.0 {
                return glib::Propagation::Proceed;
            }
            let now = Instant::now();
            let step_due = last_scroll_step
                .borrow()
                .is_none_or(|at| at.elapsed() >= Duration::from_millis(80));
            if step_due {
                let direction = if dy < 0.0 {
                    common::enums::SwitcherDirection::Backward
                } else {
                    common::enums::SwitcherDirection::Forward
                };
                scroll_commands.cycle_windows(direction);
                *last_scroll_step.borrow_mut() = Some(now);
            }
            let generation = scroll_generation.get().wrapping_add(1);
            scroll_generation.set(generation);
            let generation_cell = scroll_generation.clone();
            let commit_commands = commit_commands.clone();
            glib::timeout_add_local_once(Duration::from_millis(200), move || {
                if generation_cell.get() == generation {
                    commit_commands.commit_window_cycle();
                }
            });
            glib::Propagation::Stop
        });
        container.add_controller(scroll);

        let app_info_poll = current_app_info.clone();
        let icon_poll = app_title_icon.clone();
        let label_poll = app_title_label.clone();
        let usage_poll = usage_label.clone();
        let box_poll = app_box.clone();
        let usage_box_poll = usage_box.clone();
        let reader_poll = reader.clone();
        let last_usage_poll = Rc::new(RefCell::new(Some(Instant::now())));
        glib::timeout_add_local(Duration::from_millis(150), move || {
            let latest = reader_poll.active_window().unwrap_or_default();
            let previous = app_info_poll.borrow().clone();
            let identity_changed = app_identity(&previous) != app_identity(&latest);
            let title_changed = previous.title != latest.title;
            let has_app = !latest.is_empty();

            if identity_changed {
                *app_info_poll.borrow_mut() = latest.clone();
                box_poll.set_visible(has_app);
                if has_app {
                    let display_name = reader_poll.app_display_name(&latest);
                    update_app_icon(&icon_poll, &latest.app_id, &latest.title, latest.process_id);
                    label_poll.set_label(&display_name);
                    refresh_usage_label(&reader_poll, &usage_poll, &usage_box_poll, &latest);
                    *last_usage_poll.borrow_mut() = Some(Instant::now());
                } else {
                    label_poll.set_label("");
                    usage_poll.set_label("");
                    usage_box_poll.set_visible(false);
                    *last_usage_poll.borrow_mut() = None;
                }
            } else if title_changed {
                *app_info_poll.borrow_mut() = latest.clone();
                if has_app && !has_stable_identity(&latest) {
                    let display_name = reader_poll.app_display_name(&latest);
                    update_app_icon(&icon_poll, &latest.app_id, &latest.title, latest.process_id);
                    label_poll.set_label(&display_name);
                }
            }

            if has_app {
                let usage_due = last_usage_poll
                    .borrow()
                    .is_none_or(|at| at.elapsed() >= Duration::from_secs(2));
                if usage_due {
                    refresh_usage_label(&reader_poll, &usage_poll, &usage_box_poll, &latest);
                    *last_usage_poll.borrow_mut() = Some(Instant::now());
                }
            }

            glib::ControlFlow::Continue
        });

        Self { container }
    }

    pub fn widget(&self) -> &gtk4::Box {
        &self.container
    }
}
