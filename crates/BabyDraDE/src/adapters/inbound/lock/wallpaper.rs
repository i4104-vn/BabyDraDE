use crate::application::ports::{CapturePort, DesktopPort};
use gtk4::prelude::*;
use std::path::PathBuf;
use ui_kit::icons::get_icon;

pub(super) fn build_wallpaper_img(
    custom_path: Option<&str>,
    desktop: &dyn DesktopPort,
) -> gtk4::Picture {
    let bg_picture = gtk4::Picture::new();
    bg_picture.set_can_shrink(true);
    bg_picture.set_content_fit(gtk4::ContentFit::Cover);
    bg_picture.set_hexpand(true);
    bg_picture.set_vexpand(true);

    if let Some(path) = custom_path {
        bg_picture.set_filename(Some(path));
        return bg_picture;
    }

    if let Some(path) = desktop.wallpaper_path() {
        bg_picture.set_filename(Some(&path));
        return bg_picture;
    }

    bg_picture
}

pub(super) fn build_avatar_widget(size: i32, desktop: &dyn DesktopPort) -> gtk4::Widget {
    if let Some(avatar_path) = desktop.avatar_path() {
        let pic = gtk4::Picture::for_filename(&avatar_path);
        pic.set_size_request(size, size);
        pic.set_can_shrink(true);
        pic.add_css_class("lock-avatar");
        return pic.upcast();
    }

    let avatar_icon = get_icon("avatar-default", size);
    avatar_icon.add_css_class("lock-avatar");
    avatar_icon.set_halign(gtk4::Align::Center);
    avatar_icon.set_valign(gtk4::Align::Center);
    avatar_icon.upcast()
}

pub(super) fn capture_transition_images(capture: &dyn CapturePort) -> Vec<Option<PathBuf>> {
    let Some(display) = gtk4::gdk::Display::default() else {
        return Vec::new();
    };

    let monitors = display.monitors();
    let count = monitors.n_items();
    if count == 0 {
        return vec![capture.capture(None, 0)];
    }

    (0..count)
        .map(|index| {
            let monitor = monitors
                .item(index)
                .and_then(|obj| obj.downcast::<gtk4::gdk::Monitor>().ok());
            monitor
                .as_ref()
                .and_then(|monitor| capture.capture(monitor.connector().as_deref(), index))
        })
        .collect()
}
