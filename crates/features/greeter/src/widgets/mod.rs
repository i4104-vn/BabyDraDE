pub(crate) mod login;
pub(crate) mod splash;
pub(crate) mod top_bar;

use gtk4::prelude::*;

const AVATAR_SIZE: i32 = 110;

pub(crate) fn create_avatar_img(size: i32, user: Option<&str>) -> gtk4::Widget {
    if let Some(avatar_path) = user.and_then(crate::config::avatar_for_user) {
        let picture = gtk4::Picture::for_filename(&avatar_path);
        picture.set_size_request(size, size);
        picture.set_can_shrink(true);
        picture.add_css_class("avatar-img");
        return picture.upcast();
    }

    let logo = ui_kit::icons::get_logo_png(size);
    logo.add_css_class("avatar-img");
    logo.upcast()
}

pub(crate) fn set_avatar_for_user(holder: &gtk4::Box, user: &str) {
    while let Some(child) = holder.first_child() {
        holder.remove(&child);
    }
    holder.append(&create_avatar_img(AVATAR_SIZE, Some(user)));
}
