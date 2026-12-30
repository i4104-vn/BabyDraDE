use super::blur::pixbuf_to_rgba;
use crate::adapters::inbound::preload;
use crate::application::ports::DesktopPort;
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;
use ui_kit::icons::get_icon;

#[derive(Clone)]
struct CachedAvatar {
    path: PathBuf,
    size: i32,
    pixbuf: Pixbuf,
}

thread_local! {
    static AVATAR_CACHE: RefCell<Option<CachedAvatar>> = const { RefCell::new(None) };
}

pub(in crate::adapters::inbound::lock::view) fn build_avatar_widget(
    size: i32,
    desktop: &dyn DesktopPort,
) -> gtk4::Widget {
    let Some(avatar_path) = desktop.avatar_path() else {
        let avatar_icon = get_icon("avatar-default", size);
        avatar_icon.set_size_request(size, size);
        avatar_icon.set_hexpand(false);
        avatar_icon.set_vexpand(false);
        avatar_icon.add_css_class("lock-avatar");
        avatar_icon.set_halign(gtk4::Align::Center);
        avatar_icon.set_valign(gtk4::Align::Center);
        return avatar_icon.upcast();
    };

    let image = gtk4::Image::new();
    image.set_pixel_size(size);
    image.set_size_request(size, size);
    image.set_hexpand(false);
    image.set_vexpand(false);
    image.set_halign(gtk4::Align::Center);
    image.set_valign(gtk4::Align::Center);
    image.add_css_class("lock-avatar");

    if let Some(pixbuf) = AVATAR_CACHE.with(|cache| {
        cache
            .borrow()
            .as_ref()
            .filter(|entry| entry.path == avatar_path && entry.size == size)
            .map(|entry| entry.pixbuf.clone())
    }) {
        image.set_from_pixbuf(Some(&pixbuf));
        return image.upcast();
    }

    let image_target = image.clone();
    preload::spawn_preload(
        "babydra-lock-avatar",
        move || decode_scaled_avatar(&avatar_path, size).map(|data| (avatar_path, data)),
        move |result| {
            let Some((path, (rgba, width, height))) = result else {
                return;
            };
            let bytes = glib::Bytes::from_owned(rgba);
            let pixbuf = Pixbuf::from_bytes(
                &bytes,
                gdk_pixbuf::Colorspace::Rgb,
                true,
                8,
                width,
                height,
                width * 4,
            );
            AVATAR_CACHE.with(|cache| {
                *cache.borrow_mut() = Some(CachedAvatar {
                    path,
                    size,
                    pixbuf: pixbuf.clone(),
                });
            });
            image_target.set_from_pixbuf(Some(&pixbuf));
        },
    );

    image.upcast()
}

fn decode_scaled_avatar(path: &PathBuf, size: i32) -> Option<(Vec<u8>, i32, i32)> {
    let bytes = std::fs::read(path).ok()?;
    let circular = ui_kit::drawing::crop_circle(&bytes, size)?;
    pixbuf_to_rgba(&circular)
}
