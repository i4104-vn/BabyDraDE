use super::super::logo_button::LogoButton;
use super::super::presentation::{update_app_icon, usage_text};
use super::popover::wire_windows_popover;
use super::tracker::{attach_scroll_switcher, start_active_window_poller, ActiveAppPollTargets};
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::LeftPillPreload;
use common::protocol::ActiveWindowInfo;
use gtk4::prelude::*;
use gtk4::{Box, Button, Image, Label, Orientation};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::{PillBox, VerticalSeparator};

pub struct LeftPill {
    container: Box,
}

struct AppButtonWidgets {
    app_box: Box,
    button: Button,
    icon: Image,
    label: Label,
    usage_box: Box,
    usage_label: Label,
}

fn build_app_button(preload: &LeftPillPreload, initial: &ActiveWindowInfo) -> AppButtonWidgets {
    let has_active_window = !initial.is_empty();
    let initial_name = if has_active_window {
        preload.active_app_name.clone()
    } else {
        String::new()
    };

    let app_box = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(4)
        .valign(gtk4::Align::Center)
        .build();

    let button = Button::builder()
        .css_classes(["app-title-btn", "func-btn"])
        .build();
    if let Some(cursor) = gtk4::gdk::Cursor::from_name("pointer", None) {
        button.set_cursor(Some(&cursor));
    }

    let icon = Image::new();
    icon.set_pixel_size(16);
    icon.add_css_class("app-title-icon");
    if has_active_window {
        update_app_icon(&icon, &initial.app_id, &initial.title, initial.process_id);
    }

    let label = Label::builder()
        .label(&initial_name)
        .css_classes(["app-title"])
        .build();
    label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    label.set_max_width_chars(20);

    let title_box = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .valign(gtk4::Align::Center)
        .build();
    title_box.append(&icon);
    title_box.append(&label);

    let usage_label = Label::builder()
        .label(usage_text(preload.process_usage))
        .css_classes(["app-usage"])
        .build();
    let usage_separator = VerticalSeparator::new();
    let usage_box = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(4)
        .valign(gtk4::Align::Center)
        .build();
    usage_box.append(usage_separator.widget());
    usage_box.append(&usage_label);
    usage_box.set_visible(preload.process_usage.is_some());

    let content = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(6)
        .valign(gtk4::Align::Center)
        .build();
    content.append(&title_box);
    content.append(&usage_box);
    button.set_child(Some(&content));
    app_box.append(&button);

    AppButtonWidgets {
        app_box,
        button,
        icon,
        label,
        usage_box,
        usage_label,
    }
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
        let app_pill = PillBox::with_extra_class(0, "left-app-pill");
        let widgets = build_app_button(preload, &initial_info);
        let current_app_info = Rc::new(RefCell::new(initial_info));
        wire_windows_popover(&widgets.button, &current_app_info, &reader, &commands);

        app_pill.append(&widgets.app_box);
        container.append(app_pill.widget());

        widgets
            .app_box
            .bind_property("visible", app_pill.widget(), "visible")
            .sync_create()
            .build();
        widgets.app_box.set_visible(has_active_window);

        attach_scroll_switcher(&container, commands);
        start_active_window_poller(
            reader,
            ActiveAppPollTargets {
                current_info: current_app_info,
                icon: widgets.icon,
                label: widgets.label,
                usage_label: widgets.usage_label,
                app_box: widgets.app_box,
                usage_box: widgets.usage_box,
            },
        );

        Self { container }
    }

    pub fn widget(&self) -> &gtk4::Box {
        &self.container
    }
}
