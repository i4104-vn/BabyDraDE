use common::PowerAction;
use gtk4::prelude::*;
use gtk4::{Box, Button, GestureClick, Label, Orientation};
use services::system::HostInfoReader;
use ui_kit::icons::get_icon;
use ui_kit::overlay::context_menu::ContextMenu;

pub struct LogoButton {
    button: Button,
}

impl LogoButton {
    pub fn new() -> Self {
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

<<<<<<< HEAD
        let menu = Rc::new(
            ContextMenu::new(&button)
                .item("Open Terminal", "utilities-terminal", || {
                    let _ = std::process::Command::new("alacritty")
                        .spawn()
                        .or_else(|_| std::process::Command::new("foot").spawn());
                })
                .item("About BabyDraDE", "info", || {})
                .item("System Settings", "settings", || {})
                .separator()
                .item("Restart", "refresh", || {
                    if let Err(error) = PowerAction::Reboot.execute() {
                        tracing::warn!("cannot restart: {error}");
                    }
                })
                .item("Shut Down...", "power", || {
                    if let Err(error) = PowerAction::Shutdown.execute() {
                        tracing::warn!("cannot shut down: {error}");
                    }
                }),
        );

=======
>>>>>>> refs/remotes/origin/main
        let click = GestureClick::new();
        click.set_button(0);

        let anchor = button.clone();
        click.connect_pressed(move |gesture, _, _, _| {
            let button_num = gesture.current_button();
            if button_num == 1 || button_num == 3 {
                build_logo_menu(&anchor).popup();
            }
        });
        button.add_controller(click);

        Self { button }
    }

    pub fn widget(&self) -> &Button {
        &self.button
    }
}

impl Default for LogoButton {
    fn default() -> Self {
        Self::new()
    }
}

fn build_logo_menu(anchor: &Button) -> ContextMenu {
    let host_info = HostInfoReader::new().read();
    let system_info = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(8)
        .css_classes(["logo-system-info"])
        .build();
    add_info_row(&system_info, "Hostname", &host_info.uptime.hostname);
    add_info_row(&system_info, "OS", &host_info.os_name);
    add_info_row(&system_info, "Kernel", &host_info.kernel);
    add_info_row(&system_info, "Uptime", &host_info.uptime.formatted);
    add_info_row(&system_info, "Desktop", &host_info.desktop);

    let mut menu = ContextMenu::new(anchor).custom_widget(&system_info);
    for (action, icon, tooltip) in [
        (PowerAction::Shutdown, "power", "Shut down"),
        (PowerAction::Reboot, "restart", "Restart"),
        (PowerAction::Sleep, "sleep", "Suspend"),
        (PowerAction::Logout, "logout", "Log out"),
    ] {
        menu = menu.footer_button(icon, tooltip, move || {
            if let Err(error) = action.execute() {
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
