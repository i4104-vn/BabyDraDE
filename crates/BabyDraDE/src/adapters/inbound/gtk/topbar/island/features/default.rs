use crate::adapters::inbound::gtk::topbar::island::{IslandCtx, IslandFeature};
use gtk4::prelude::*;
use gtk4::{Box, Label, Orientation};
use ui_kit::icons::get_icon;

pub struct DefaultFeature {
    container: Box,
}

impl DefaultFeature {
    pub fn new() -> Self {
        let container = Box::builder()
            .orientation(Orientation::Horizontal)
            .valign(gtk4::Align::Center)
            .halign(gtk4::Align::Fill)
            .hexpand(true)
            .css_classes(["notch-content", "default-notch"])
            .build();

        let center_box = gtk4::CenterBox::builder()
            .hexpand(true)
            .valign(gtk4::Align::Center)
            .build();

        let icon = get_icon("logo", 14);
        icon.set_margin_start(4);
        center_box.set_start_widget(Some(&icon));

        let label = Label::builder()
            .label("BabyDraDE")
            .halign(gtk4::Align::Center)
            .css_classes(["island-title", "notch-player-text"])
            .build();
        center_box.set_center_widget(Some(&label));

        let spacer = Box::builder().width_request(18).build();
        center_box.set_end_widget(Some(&spacer));
        container.append(&center_box);

        Self { container }
    }
}

impl Default for DefaultFeature {
    fn default() -> Self {
        Self::new()
    }
}

impl IslandFeature for DefaultFeature {
    fn id(&self) -> &'static str {
        "default"
    }

    fn priority(&self) -> u32 {
        0
    }

    fn is_alive(&self) -> bool {
        true
    }

    fn build(&mut self, _ctx: &IslandCtx) -> gtk4::Widget {
        self.container.clone().upcast()
    }
}
