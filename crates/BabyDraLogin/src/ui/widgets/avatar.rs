use common::constants::greeter::GREETER_AVATAR_SIZE;
use gtk4::prelude::*;

pub(crate) fn create_avatar_img(size: i32, user: Option<&str>) -> gtk4::Widget {
    if let Some(avatar_path) = user.and_then(crate::config::avatar_for_user) {
        if let Ok(bytes) = std::fs::read(&avatar_path) {
            if let Some(circular) = ui_kit::drawing::crop_circle(&bytes, size) {
                let image = gtk4::Image::from_pixbuf(Some(&circular));
                image.set_pixel_size(size);
                image.set_size_request(size, size);
                image.set_halign(gtk4::Align::Center);
                image.set_valign(gtk4::Align::Center);
                image.add_css_class("avatar-img");
                return image.upcast();
            }
        }
    }

    let logo = ui_kit::icons::get_logo_png(size);
    logo.set_size_request(size, size);
    logo.add_css_class("avatar-img");
    logo.upcast()
}

pub(crate) fn set_avatar_for_user(holder: &gtk4::Box, user: &str) {
    while let Some(child) = holder.first_child() {
        holder.remove(&child);
    }
    holder.append(&create_avatar_img(GREETER_AVATAR_SIZE, Some(user)));
}
