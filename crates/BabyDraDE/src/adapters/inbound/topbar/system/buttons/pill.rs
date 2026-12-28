use super::logo_button::LogoButton;
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::LeftPillPreload;
use crate::domain::topbar::ProcessUsage;
use common::constants::topbar::{
    APP_WINDOWS_POPOVER_GROUP_THRESHOLD, APP_WINDOWS_POPOVER_TITLE_MAX_CHARS,
    APP_WINDOWS_POPOVER_TOGGLE_GUARD_MS, LAYOUT_HOVER_GRACE,
};
use common::protocol::ActiveWindowInfo;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Box, Button, GestureClick, Image, Label, Orientation, Popover};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use ui_kit::overlay::context_menu::{build_menu_button, create_footer_btn, menu_label, menu_row};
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

fn is_same_app(first: &ActiveWindowInfo, second: &ActiveWindowInfo) -> bool {
    let (first_id, second_id) = (first.app_id.trim(), second.app_id.trim());
    if !first_id.is_empty() && !second_id.is_empty() {
        return first_id == second_id;
    }
    match (first.process_id, second.process_id) {
        (Some(first_pid), Some(second_pid)) => first_pid == second_pid,
        _ => !first.title.trim().is_empty() && first.title == second.title,
    }
}

fn same_app_windows(
    current: &ActiveWindowInfo,
    windows: &[ActiveWindowInfo],
) -> Vec<ActiveWindowInfo> {
    let mut result: Vec<ActiveWindowInfo> = windows
        .iter()
        .filter(|window| is_same_app(current, window))
        .cloned()
        .collect();
    let contains_current = result
        .iter()
        .any(|window| window.app_id == current.app_id && window.title == current.title);
    if !contains_current {
        result.insert(0, current.clone());
    }
    result
}

fn window_row(
    window: &ActiveWindowInfo,
    label: &str,
    is_current: bool,
    popover: &gtk4::Popover,
    commands: Arc<dyn TopbarCommandPort>,
) -> Box {
    let app_id = window.app_id.clone();
    let title = window.title.clone();

    let content = menu_row();
    let app_icon = Image::new();
    app_icon.set_valign(gtk4::Align::Center);
    update_app_icon(&app_icon, &window.app_id, &window.title, window.process_id);
    content.append(&app_icon);
    let title_label = menu_label(label);
    title_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    title_label.set_max_width_chars(18);
    if is_current {
        let escaped = glib::markup_escape_text(label);
        title_label.set_markup(&format!("<b>{escaped}</b>"));
    }
    content.append(&title_label);
    let title_button = build_menu_button(content, false, true);
    title_button.set_hexpand(true);
    let activate_commands = commands.clone();
    let activate_popover = popover.clone();
    let activate_app_id = app_id.clone();
    let activate_title = title.clone();
    title_button.connect_clicked(move |_| {
        ui_kit::overlay::popdown_popover_animated(&activate_popover);
        activate_commands.activate_window(&activate_app_id, &activate_title);
    });

    let close_button = create_footer_btn("close", "Close Window");
    let close_popover = popover.clone();
    close_button.connect_clicked(move |_| {
        ui_kit::overlay::popdown_popover_animated(&close_popover);
        commands.close_window(&app_id, &title);
    });

    let row = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(2)
        .build();
    row.append(&title_button);
    row.append(&close_button);
    row
}

fn truncate_title(title: &str, max_chars: usize) -> String {
    if title.chars().count() <= max_chars {
        return title.to_string();
    }
    let kept: String = title.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{kept}…")
}

fn should_group_windows(window_count: usize) -> bool {
    window_count > APP_WINDOWS_POPOVER_GROUP_THRESHOLD
}

fn group_windows_by_app(
    windows: &[ActiveWindowInfo],
) -> Vec<(ActiveWindowInfo, Vec<ActiveWindowInfo>)> {
    let mut groups: Vec<(ActiveWindowInfo, Vec<ActiveWindowInfo>)> = Vec::new();
    for window in windows {
        if let Some((_, group_windows)) = groups
            .iter_mut()
            .find(|(representative, _)| is_same_app(representative, window))
        {
            group_windows.push(window.clone());
        } else {
            groups.push((window.clone(), vec![window.clone()]));
        }
    }
    groups
}

fn fill_windows_list(
    list: &Box,
    popover: &Popover,
    submenus: &Rc<RefCell<Vec<Popover>>>,
    current: &ActiveWindowInfo,
    reader: &Arc<dyn TopbarReadPort>,
    commands: &Arc<dyn TopbarCommandPort>,
) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    submenus.borrow_mut().clear();
    let windows = reader.windows();
    if windows.is_empty() {
        list.append(&menu_label("No open windows"));
        return;
    }
    if should_group_windows(windows.len()) {
        fill_app_groups(list, popover, submenus, current, &windows, reader, commands);
        return;
    }
    for window in &windows {
        let activate_popovers = [popover.clone()];
        let row = window_row_for_popover(
            window,
            current,
            &activate_popovers,
            popover,
            list,
            reader,
            commands,
        );
        list.append(&row);
    }
}

fn fill_app_groups(
    list: &Box,
    popover: &Popover,
    submenus: &Rc<RefCell<Vec<Popover>>>,
    current: &ActiveWindowInfo,
    windows: &[ActiveWindowInfo],
    reader: &Arc<dyn TopbarReadPort>,
    commands: &Arc<dyn TopbarCommandPort>,
) {
    for (representative, group_windows) in group_windows_by_app(windows) {
        let display_name = reader.app_display_name(&representative);
        let raw_name = if !display_name.trim().is_empty() {
            display_name
        } else if !representative.title.trim().is_empty() {
            representative.title.clone()
        } else {
            representative.app_id.clone()
        };
        let name = truncate_title(&raw_name, APP_WINDOWS_POPOVER_TITLE_MAX_CHARS);
        let is_current_app = group_windows
            .iter()
            .any(|window| window.app_id == current.app_id && window.title == current.title);

        let submenu = Popover::builder()
            .css_classes(["app-windows-submenu-popover"])
            .has_arrow(false)
            .autohide(false)
            .position(gtk4::PositionType::Right)
            .build();
        ui_kit::overlay::attach_popover_motion(&submenu);
        let submenu_list = Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(2)
            .css_classes(["app-windows-list"])
            .build();
        submenu.set_child(Some(&submenu_list));
        for window in &group_windows {
            let activate_popovers = vec![popover.clone(), submenu.clone()];
            let row = window_row_for_popover(
                window,
                current,
                &activate_popovers,
                &submenu,
                &submenu_list,
                reader,
                commands,
            );
            submenu_list.append(&row);
        }

        let app_row = build_app_row(&representative, &name, is_current_app, &submenu, submenus);
        submenu.set_parent(&app_row);
        submenus.borrow_mut().push(submenu);
        list.append(&app_row);
    }
}

fn window_row_for_popover(
    window: &ActiveWindowInfo,
    current: &ActiveWindowInfo,
    activate_popovers: &[Popover],
    empty_popover: &Popover,
    list: &Box,
    reader: &Arc<dyn TopbarReadPort>,
    commands: &Arc<dyn TopbarCommandPort>,
) -> Box {
    let is_current = window.app_id == current.app_id && window.title == current.title;
    let raw_label = if window.title.trim().is_empty() {
        reader.app_display_name(window)
    } else {
        window.title.clone()
    };
    let label = truncate_title(&raw_label, APP_WINDOWS_POPOVER_TITLE_MAX_CHARS);
    let usage = window.process_id.and_then(|pid| reader.process_usage(pid));
    open_window_row(
        window,
        &label,
        is_current,
        usage,
        activate_popovers,
        empty_popover,
        list,
        commands.clone(),
    )
}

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

fn build_app_row(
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

fn build_usage_metric(icon_name: &str, text: &str) -> Box {
    let metric = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(3)
        .valign(gtk4::Align::Center)
        .build();
    let icon = ui_kit::icons::get_icon(icon_name, 12);
    icon.set_valign(gtk4::Align::Center);
    let label = Label::new(Some(text));
    label.set_valign(gtk4::Align::Center);
    metric.append(&icon);
    metric.append(&label);
    metric
}

fn build_window_usage_box(usage: Option<ProcessUsage>) -> Box {
    let usage_box = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(6)
        .css_classes(["app-window-usage"])
        .valign(gtk4::Align::Center)
        .build();
    let Some(usage) = usage else {
        usage_box.set_visible(false);
        return usage_box;
    };

    usage_box.append(&build_usage_metric(
        "activity",
        &format!("{:.0}%", usage.cpu_percent),
    ));
    usage_box.append(&build_usage_metric(
        "drive-harddisk",
        &format_ram_bytes(usage.ram_bytes),
    ));
    usage_box
}

fn open_window_row(
    window: &ActiveWindowInfo,
    label: &str,
    is_current: bool,
    usage: Option<ProcessUsage>,
    activate_popovers: &[Popover],
    empty_popover: &Popover,
    list: &Box,
    commands: Arc<dyn TopbarCommandPort>,
) -> Box {
    let app_id = window.app_id.clone();
    let title = window.title.clone();

    let content = menu_row();
    let app_icon = Image::new();
    app_icon.set_valign(gtk4::Align::Center);
    update_app_icon(&app_icon, &window.app_id, &window.title, window.process_id);
    content.append(&app_icon);
    let title_label = menu_label(label);
    title_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    if is_current {
        let escaped = glib::markup_escape_text(label);
        title_label.set_markup(&format!("<b>{escaped}</b>"));
    }
    content.append(&title_label);
    let title_button = build_menu_button(content, false, true);
    title_button.set_hexpand(true);
    let activate_commands = commands.clone();
    let activate_popovers: Vec<Popover> = activate_popovers.to_vec();
    let activate_app_id = app_id.clone();
    let activate_title = title.clone();
    title_button.connect_clicked(move |_| {
        for popover in &activate_popovers {
            ui_kit::overlay::popdown_popover_animated(popover);
        }
        activate_commands.activate_window(&activate_app_id, &activate_title);
    });

    let usage_box = build_window_usage_box(usage);

    let row = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(2)
        .build();
    let close_button = create_footer_btn("close", "Close Window");
    {
        let close_row = row.clone();
        let close_list = list.clone();
        let close_empty_popover = empty_popover.clone();
        let close_app_id = app_id.clone();
        let close_title = title.clone();
        close_button.connect_clicked(move |_| {
            close_list.remove(&close_row);
            commands.close_window(&close_app_id, &close_title);
            if close_list.first_child().is_none() {
                ui_kit::overlay::popdown_popover_animated(&close_empty_popover);
            }
        });
    }
    row.append(&title_button);
    row.append(&usage_box);
    row.append(&close_button);
    row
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

    let app_windows = same_app_windows(info, &reader.windows());
    let multiple = app_windows.len() >= 2;

    let mut menu = ui_kit::overlay::context_menu::ContextMenu::new(anchor);
    if multiple {
        menu = menu.with_width(200);
        for window in &app_windows {
            let label = if window.title.trim().is_empty() {
                reader.app_display_name(window)
            } else {
                window.title.clone()
            };
            let is_current = window.app_id == info.app_id && window.title == info.title;
            let row_commands = commands.clone();
            let row_window = window.clone();
            menu = menu.custom_items(move |vbox, popover| {
                vbox.append(&window_row(
                    &row_window,
                    &label,
                    is_current,
                    popover,
                    row_commands,
                ));
            });
        }
        menu = menu.separator();
    }

    let new_app_id = info.app_id.clone();
    let new_title = info.title.clone();
    let new_pid = info.process_id;
    let new_commands = commands.clone();
    let close_app_id = info.app_id.clone();
    let close_title = info.title.clone();
    let close_commands = commands.clone();
    let close_all_app_id = info.app_id.clone();
    let close_all_commands = commands;

    let menu = menu
        .item("New Window", "plus", move || {
            new_commands.new_window(&new_app_id, &new_title, new_pid);
        })
        .item("Close Window", "close", move || {
            close_commands.close_window(&close_app_id, &close_title);
        })
        .destructive_item("Close All Windows", "close", move || {
            close_all_commands.close_all_windows(&close_all_app_id);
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
    fn same_app_windows_groups_by_app_id() {
        let current = info("code", "main.rs - Code", Some(42));
        let windows = vec![
            info("code", "main.rs - Code", Some(42)),
            info("code", "lib.rs - Code", Some(42)),
            info("firefox", "Inbox - Firefox", Some(7)),
        ];

        assert_eq!(
            same_app_windows(&current, &windows)
                .iter()
                .map(|window| window.title.as_str())
                .collect::<Vec<_>>(),
            vec!["main.rs - Code", "lib.rs - Code"]
        );
    }

    #[test]
    fn same_app_windows_falls_back_to_process_id_without_app_id() {
        let current = info("", "Terminal", Some(9));
        let windows = vec![
            info("", "Terminal", Some(9)),
            info("", "Terminal", Some(10)),
            info("", "Editor", Some(9)),
        ];

        let grouped = same_app_windows(&current, &windows);
        assert_eq!(grouped.len(), 2);
        assert!(grouped.iter().all(|window| window.process_id == Some(9)));
    }

    #[test]
    fn same_app_windows_inserts_current_when_missing_from_the_list() {
        let current = info("code", "new.rs - Code", Some(42));
        let windows = vec![info("code", "main.rs - Code", Some(42))];

        let grouped = same_app_windows(&current, &windows);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0], current);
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

    #[test]
    fn truncate_title_keeps_short_names_unchanged() {
        assert_eq!(truncate_title("Firefox", 25), "Firefox");
        assert_eq!(truncate_title("", 25), "");
    }

    #[test]
    fn truncate_title_limits_long_names_to_the_max_chars() {
        let truncated = truncate_title("A very long application name here", 25);
        assert_eq!(truncated.chars().count(), 25);
        assert!(truncated.ends_with('…'));

        let exact = "1234567890123456789012345";
        assert_eq!(truncate_title(exact, 25), exact);
    }

    #[test]
    fn truncate_title_counts_characters_not_bytes() {
        let title = "Ứng dụng trình duyệt rất dài ở đây";
        let truncated = truncate_title(title, 25);
        assert_eq!(truncated.chars().count(), 25);
        assert!(truncated.ends_with('…'));
    }

    #[test]
    fn grouping_only_starts_above_ten_windows() {
        assert!(!should_group_windows(0));
        assert!(!should_group_windows(10));
        assert!(should_group_windows(11));
    }

    #[test]
    fn group_windows_by_app_collects_every_window_under_its_app() {
        let windows = vec![
            info("firefox", "Inbox - Firefox", Some(7)),
            info("code", "main.rs - Code", Some(42)),
            info("firefox", "Docs - Firefox", Some(7)),
            info("code", "lib.rs - Code", Some(42)),
            info("terminal", "Terminal", Some(9)),
        ];

        let groups = group_windows_by_app(&windows);

        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].0.app_id, "firefox");
        assert_eq!(
            groups[0]
                .1
                .iter()
                .map(|window| window.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Inbox - Firefox", "Docs - Firefox"]
        );
        assert_eq!(groups[1].0.app_id, "code");
        assert_eq!(groups[1].1.len(), 2);
        assert_eq!(groups[2].0.title, "Terminal");
        assert_eq!(groups[2].1.len(), 1);
    }
}
