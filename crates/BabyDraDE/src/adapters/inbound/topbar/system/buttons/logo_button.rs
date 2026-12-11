use crate::application::commands::power::{ExecutePowerActionCommand, ExecutePowerActionHandler};
use crate::domain::topbar::HostDetails;
use common::PowerAction;
use gtk4::prelude::*;
use gtk4::{Box, Button, GestureClick, Label, Orientation};
use std::sync::Arc;
use ui_kit::icons::get_icon;
use ui_kit::overlay::context_menu::ContextMenu;

pub struct LogoButton {
    button: Button,
}

impl LogoButton {
    pub fn new(host_info: HostDetails, power_action: Arc<ExecutePowerActionHandler>) -> Self {
        let button = Button::builder()
            .css_classes(["panel-logo-btn"])
            .tooltip_text("BabyDraDE")
            .valign(gtk4::Align::Center)
            .halign(gtk4::Align::Center)
            .build();

        if let Some(cursor) = gtk4::gdk::Cursor::from_name("pointer", None) {
            button.set_cursor(Some(&cursor));
        }

        let icon = get_icon("logo", 16);
        button.set_child(Some(&icon));

        let click = GestureClick::new();
        click.set_button(0);

        let anchor = button.clone();
        let host_info = Arc::new(host_info);
        click.connect_pressed(move |gesture, _, _, _| {
            let button_num = gesture.current_button();
            if button_num == 1 || button_num == 3 {
                build_logo_menu(&anchor, host_info.as_ref(), power_action.clone()).popup();
            }
        });
        button.add_controller(click);

        Self { button }
    }

    pub fn widget(&self) -> &Button {
        &self.button
    }
}

fn build_logo_menu(
    anchor: &Button,
    host_info: &HostDetails,
    power_action: Arc<ExecutePowerActionHandler>,
) -> ContextMenu {
    let system_info = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(8)
        .css_classes(["logo-system-info"])
        .build();
    add_info_row(&system_info, "Hostname", &host_info.hostname);
    add_info_row(&system_info, "OS", &host_info.os_name);
    add_info_row(&system_info, "Kernel", &host_info.kernel);
    add_info_row(&system_info, "Uptime", &host_info.uptime);
    add_info_row(&system_info, "Desktop", &host_info.desktop);

    let mut menu = ContextMenu::new(anchor).custom_widget(&system_info);
    for (action, icon, tooltip) in [
        (PowerAction::Shutdown, "power", "Shut down"),
        (PowerAction::Reboot, "restart", "Restart"),
        (PowerAction::Sleep, "sleep", "Suspend"),
        (PowerAction::Logout, "logout", "Log out"),
    ] {
        let power_action = power_action.clone();
        menu = menu.footer_button(icon, tooltip, move || {
            let command = ExecutePowerActionCommand { action };
            if let Err(error) = power_action.execute(command) {
                tracing::warn!(?action, "cannot execute power action: {error}");
            }
        });
    }

    menu
}

fn add_info_row(container: &Box, name: &str, value: &str) {
    let row = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(16)
        .build();
    let label = Label::builder()
        .label(name)
        .xalign(0.0)
        .css_classes(["logo-system-info-label"])
        .build();
    let value = Label::builder()
        .label(value)
        .xalign(1.0)
        .hexpand(true)
        .ellipsize(gtk4::pango::EllipsizeMode::End)
        .max_width_chars(32)
        .css_classes(["logo-system-info-value"])
        .build();
    row.append(&label);
    row.append(&value);
    container.append(&row);
}
