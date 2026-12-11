use super::logo_button::LogoButton;
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::LeftPillPreload;
use crate::domain::topbar::ProcessUsage;
use common::protocol::{ActiveWindowInfo, WindowAction};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Box, Button, GestureClick, Image, Label, Orientation};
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
                scroll_commands.cycle_windows(dy < 0.0);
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

fn refresh_usage_label(
    reader: &Arc<dyn TopbarReadPort>,
    usage_label: &Label,
    usage_box: &Box,
    info: &ActiveWindowInfo,
) {
    let usage = info.process_id.and_then(|pid| reader.process_usage(pid));
    usage_box.set_visible(usage.is_some());
    usage_label.set_label(&usage_text(usage));
}

fn usage_text(usage: Option<ProcessUsage>) -> String {
    match usage {
        Some(usage) => format!(
            "CPU: {:.0}% - RAM: {}",
            usage.cpu_percent,
            format_ram_bytes(usage.ram_bytes)
        ),
        None => String::new(),
    }
}

fn format_ram_bytes(bytes: u64) -> String {
    const MIB: u64 = 1024 * 1024;
    let mib = bytes / MIB;
    if mib >= 1024 {
        format!("{:.1} GB", mib as f64 / 1024.0)
    } else {
        format!("{mib} MB")
    }
}

fn update_app_icon(icon: &Image, app_id: &str, title: &str, process_id: Option<u32>) {
    if let Some(gicon) = ui_kit::resolve_app_gicon_for_window_pid(app_id, title, process_id) {
        icon.set_from_gicon(&gicon);
        icon.set_pixel_size(16);
        return;
    }
    icon.set_icon_name(Some("application-x-executable"));
    icon.set_pixel_size(16);
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AppIdentity {
    app_id: String,
    process_id: Option<u32>,
}

fn app_identity(info: &ActiveWindowInfo) -> AppIdentity {
    AppIdentity {
        app_id: info.app_id.clone(),
        process_id: info.process_id,
    }
}

fn has_stable_identity(info: &ActiveWindowInfo) -> bool {
    !info.app_id.trim().is_empty() || info.process_id.is_some()
}

fn show_window_action_menu(
    anchor: &Button,
    info: &ActiveWindowInfo,
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) {
    if info.is_empty() {
        return;
    }

    let display_title = reader.app_display_name(info);
    let app_id_close = info.app_id.clone();
    let title_close = info.title.clone();
    let minimize_commands = commands.clone();
    let maximize_commands = commands.clone();
    let fullscreen_commands = commands.clone();
    let close_commands = commands;

    let menu = ui_kit::overlay::context_menu::ContextMenu::new(anchor)
        .item_sensitive(&display_title, "info", false, || {})
        .separator()
        .item("Minimize Window", "eye-off", move || {
            minimize_commands.request_window_action(WindowAction::Minimize);
        })
        .item("Maximize Window", "square", move || {
            maximize_commands.request_window_action(WindowAction::Maximize);
        })
        .item("Toggle Fullscreen", "display", move || {
            fullscreen_commands.request_window_action(WindowAction::Fullscreen);
        })
        .separator()
        .item("Close Window", "close", move || {
            close_commands.close_window(&app_id_close, &title_close);
        });
    menu.popup();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(app_id: &str, title: &str, process_id: Option<u32>) -> ActiveWindowInfo {
        ActiveWindowInfo {
            app_id: app_id.to_string(),
            title: title.to_string(),
            process_id,
        }
    }

    #[test]
    fn title_change_keeps_the_same_app_identity() {
        let first = info("firefox", "notes.md - Firefox", Some(42));
        let renamed = info("firefox", "other.md - Firefox", Some(42));
        assert_eq!(app_identity(&first), app_identity(&renamed));

        let other_pid = info("firefox", "notes.md - Firefox", Some(43));
        let other_app = info("chromium", "notes.md - Firefox", Some(42));
        assert_ne!(app_identity(&first), app_identity(&other_pid));
        assert_ne!(app_identity(&first), app_identity(&other_app));
    }

    #[test]
    fn stable_identity_does_not_depend_on_the_title() {
        assert!(has_stable_identity(&info("firefox", "", None)));
        assert!(has_stable_identity(&info("", "", Some(42))));
        assert!(!has_stable_identity(&info("", "Firefox", None)));
    }

    #[test]
    fn usage_text_formats_cpu_and_ram() {
        assert_eq!(usage_text(None), "");
        assert_eq!(
            usage_text(Some(ProcessUsage {
                cpu_percent: 12.4,
                ram_bytes: 512 * 1024 * 1024,
            })),
            "CPU: 12% - RAM: 512 MB"
        );
        assert_eq!(
            usage_text(Some(ProcessUsage {
                cpu_percent: 3.6,
                ram_bytes: 1536 * 1024 * 1024,
            })),
            "CPU: 4% - RAM: 1.5 GB"
        );
    }
}
