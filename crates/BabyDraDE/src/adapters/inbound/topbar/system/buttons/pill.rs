use super::super::app_menu::AppMenu;
use super::logo_button::LogoButton;
use crate::application::commands::power::ExecutePowerActionHandler;
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use crate::application::queries::LeftPillPreload;
use gtk4::prelude::*;
use gtk4::{Box, Orientation};
use std::sync::Arc;
use ui_kit::PillBox;

pub struct LeftPill {
    container: Box,
    app_menu: AppMenu,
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

        let app_pill = PillBox::with_extra_class(0, "left-app-pill");
        let app_menu = AppMenu::new(
            preload.active_window.clone(),
            &preload.active_app_name,
            reader,
            commands,
        );
        app_pill.append(app_menu.widget());
        container.append(app_pill.widget());

        app_menu
            .widget()
            .bind_property("visible", app_pill.widget(), "visible")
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
