use crate::application::commands::topbar::{DisplayCommandHandler, SetBrightnessCommand};
use crate::application::ports::{TopbarCommandPort, TopbarReadPort};
use gtk4::prelude::*;
use services::i18n::trans;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use ui_kit::components::{create_slider_header, PillSlider};
use ui_kit::icons::get_icon_colored;

fn get_brightness_icon_name(val: f64) -> &'static str {
    match true {
        _ if val <= 20.0 => "brightness-low",
        _ if val <= 70.0 => "brightness-medium",
        _ => "brightness",
    }
}

pub fn create_brightness(
    reader: Arc<dyn TopbarReadPort>,
    commands: Arc<dyn TopbarCommandPort>,
) -> (gtk4::Box, Rc<dyn Fn(f64)>) {
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    main_box.add_css_class("control-slider-card");

    let initial_val = reader.brightness();
    let (header_box, value_label) = create_slider_header(&trans("common.brightness"), initial_val);

    let row_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);

    let icon_container = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    icon_container.set_valign(gtk4::Align::Center);
    icon_container.set_halign(gtk4::Align::Start);
    icon_container.set_margin_start(10);

    let current_icon_name = Rc::new(RefCell::new(get_brightness_icon_name(initial_val)));
    let update_icon = {
        let icon_container = icon_container.clone();
        let current_icon_name = current_icon_name.clone();
        Rc::new(move |val: f64| {
            let new_name = get_brightness_icon_name(val);
            if *current_icon_name.borrow() != new_name {
                *current_icon_name.borrow_mut() = new_name;
                if let Some(old) = icon_container.first_child() {
                    icon_container.remove(&old);
                }
                let icon_widget = get_icon_colored(new_name, 16, "#ffffff");
                icon_widget.add_css_class("slider-overlay-icon");
                icon_container.append(&icon_widget);
            }
        })
    };

    let initial_icon = get_icon_colored(get_brightness_icon_name(initial_val), 16, "#ffffff");
    initial_icon.add_css_class("slider-overlay-icon");
    icon_container.append(&initial_icon);

    let update_icon_drag = update_icon.clone();
    let slider = PillSlider::new_range(1.0, 100.0, 1.0, initial_val, move |val| {
        update_icon_drag(val);
    });
    slider.bind_label(&value_label);
    slider.add_scroll_to(&row_box);

    let update_icon_debounced = update_icon.clone();
    let display_handler = Arc::new(DisplayCommandHandler::new(commands.clone(), commands));
    slider.connect_debounced(80, move |val| {
        display_handler.set_brightness(SetBrightnessCommand { brightness: val });
        update_icon_debounced(val);
    });

    let overlay = gtk4::Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_valign(gtk4::Align::Center);
    overlay.set_child(Some(&slider.container));
    overlay.add_overlay(&icon_container);

    row_box.append(&overlay);

    main_box.append(&header_box);
    main_box.append(&row_box);

    let slider_sync = slider.clone();
    let update_icon_sync = update_icon.clone();
    let value_label_sync = value_label.clone();
    let sync_callback: Rc<dyn Fn(f64)> = Rc::new(move |val: f64| {
        slider_sync.set_value_silent(val);
        value_label_sync.set_text(&format!("{:.0}%", val));
        update_icon_sync(val);
    });

    (main_box, sync_callback)
}
