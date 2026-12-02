use gtk4::prelude::*;
use gtk4::{Box, Orientation};
use ui_kit::PillBox;

use super::super::app_menu::AppMenu;
use super::logo_button::LogoButton;

pub struct LeftPill {
    container: Box,
    app_menu: AppMenu,
}

impl LeftPill {
    pub fn new() -> Self {
        let container = Box::builder()
            .css_classes(["left-cluster"])
            .orientation(Orientation::Horizontal)
            .spacing(6)
            .valign(gtk4::Align::Center)
            .build();

        let logo_button = LogoButton::new();
        container.append(&ui_kit::components::wrap_with_spotlight(
            logo_button.widget(),
            9999.0,
        ));

        let app_pill = PillBox::with_extra_class(0, "left-app-pill");
        let app_menu = AppMenu::new();
        app_pill.append(app_menu.widget());
        let app_pill_spot = ui_kit::components::wrap_with_spotlight(app_pill.widget(), 9999.0);
        container.append(&app_pill_spot);

        app_menu
            .widget()
            .bind_property("visible", &app_pill_spot, "visible")
            .sync_create()
            .build();

        Self {
            container,
            app_menu,
        }
    }

    pub fn set_active_app(&self, name: &str) {
        self.app_menu.set_active_app(name);
    }

    pub fn widget(&self) -> &gtk4::Box {
        &self.container
    }
}

impl Default for LeftPill {
    fn default() -> Self {
        Self::new()
    }
}
