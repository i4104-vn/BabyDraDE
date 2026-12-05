use std::cell::RefCell;
use std::rc::Rc;

use gtk4::pango::EllipsizeMode;
use gtk4::prelude::*;
use gtk4::{Align, CenterBox, Label, Orientation};
use ui_kit::icons::get_icon;

#[derive(Clone)]
pub struct NotchWidget {
    pub container: gtk4::Box,
    pub icon_container: gtk4::Box,
    pub title_label: Label,
    pub value_label: Option<Label>,
    current_icon_name: Rc<RefCell<String>>,
}

impl NotchWidget {
    pub fn new(icon_name: &str, title: &str) -> Self {
        Self::create(icon_name, title, None)
    }

    pub fn with_value(icon_name: &str, title: &str, initial_value: &str) -> Self {
        Self::create(icon_name, title, Some(initial_value))
    }

    pub fn build(icon_name: &str, title: &str, initial_value: &str) -> Self {
        Self::with_value(icon_name, title, initial_value)
    }

    fn create(icon_name: &str, title: &str, initial_value: Option<&str>) -> Self {
        let container = gtk4::Box::new(Orientation::Horizontal, 0);
        container.add_css_class("notch-content");
        container.set_valign(Align::Center);
        container.set_halign(Align::Fill);
        container.set_hexpand(true);
        container.set_vexpand(true);
        container.set_focusable(false);
        container.set_can_focus(false);

        let center_box = CenterBox::new();
        center_box.set_hexpand(true);
        center_box.set_valign(Align::Center);

        let icon_container = gtk4::Box::new(Orientation::Horizontal, 0);
        icon_container.set_valign(Align::Center);
        icon_container.set_halign(Align::Start);
        icon_container.set_margin_start(4);
        let icon_widget = get_icon(icon_name, 14);
        icon_widget.set_valign(Align::Center);
        icon_widget.set_halign(Align::Start);
        icon_container.append(&icon_widget);

        let title_label = Label::new(Some(title));
        title_label.add_css_class("notch-player-text");
        title_label.set_valign(Align::Center);
        title_label.set_halign(Align::Center);
        title_label.set_xalign(0.5);
        title_label.set_ellipsize(EllipsizeMode::End);
        title_label.set_single_line_mode(true);

        center_box.set_start_widget(Some(&icon_container));
        center_box.set_center_widget(Some(&title_label));

        let value_label = match initial_value {
            Some(value) => {
                let label = Label::new(Some(value));
                label.add_css_class("notch-system-value");
                label.set_valign(Align::Center);
                label.set_halign(Align::End);
                label.set_xalign(1.0);
                label.set_margin_end(4);
                center_box.set_end_widget(Some(&label));
                Some(label)
            }
            None => {
                let spacer = gtk4::Box::builder().width_request(18).build();
                center_box.set_end_widget(Some(&spacer));
                None
            }
        };

        container.append(&center_box);

        Self {
            container,
            icon_container,
            title_label,
            value_label,
            current_icon_name: Rc::new(RefCell::new(icon_name.to_string())),
        }
    }

    pub fn set_icon(&self, icon_name: &str) {
        let mut current = self.current_icon_name.borrow_mut();
        if *current != icon_name {
            *current = icon_name.to_string();
            while let Some(child) = self.icon_container.first_child() {
                self.icon_container.remove(&child);
            }
            let icon = get_icon(icon_name, 14);
            icon.set_valign(Align::Center);
            icon.set_halign(Align::Start);
            self.icon_container.append(&icon);
        }
    }

    pub fn set_title(&self, text: &str) {
        self.title_label.set_text(text);
    }

    pub fn set_value(&self, text: &str) {
        if let Some(label) = &self.value_label {
            label.set_text(text);
        }
    }

    pub fn update(&self, icon_name: &str, value_text: &str) {
        self.set_icon(icon_name);
        self.set_value(value_text);
    }

    pub fn update_all(&self, icon_name: &str, title_text: &str, value_text: &str) {
        self.set_icon(icon_name);
        self.set_title(title_text);
        self.set_value(value_text);
    }
}
