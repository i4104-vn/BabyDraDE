use super::blur::{box_blur_rgba, pixbuf_to_rgba, rgba_to_texture};
use crate::adapters::inbound::preload;
use crate::application::ports::DesktopPort;
use common::constants::lock::{LOCK_WALLPAPER_BLUR_RADIUS, LOCK_WALLPAPER_MAX_DIMENSION};
use gtk4::gdk;
use gtk4::gdk_pixbuf::{InterpType, Pixbuf, PixbufLoader};
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use ui_kit::icons::get_icon;

#[derive(Clone)]
struct CachedWallpaper {
    path: Option<PathBuf>,
    texture: gdk::Texture,
}

#[derive(Clone)]
struct CachedAvatar {
    path: PathBuf,
    size: i32,
    pixbuf: Pixbuf,
}

struct DecodedRgba {
    path: Option<PathBuf>,
    rgba: Vec<u8>,
    width: i32,
    height: i32,
}

thread_local! {
    static WALLPAPER_CACHE: RefCell<Option<CachedWallpaper>> = const { RefCell::new(None) };
    static WALLPAPER_LOADING: RefCell<bool> = const { RefCell::new(false) };
    static AVATAR_CACHE: RefCell<Option<CachedAvatar>> = const { RefCell::new(None) };
}

pub fn preload_wallpaper(desktop: Arc<dyn DesktopPort>) {
    let target_path = desktop.lock_wallpaper_path();
    let is_cached = WALLPAPER_CACHE.with(|cache| {
        cache
            .borrow()
            .as_ref()
            .is_some_and(|entry| entry.path == target_path)
    });
    if is_cached {
        return;
    }

    let already_loading = WALLPAPER_LOADING.with(|flag| {
        let mut loading = flag.borrow_mut();
        if *loading {
            true
        } else {
            *loading = true;
            false
        }
    });
    if already_loading {
        return;
    }

    preload::spawn_preload(
        "babydra-lock-wallpaper",
        move || decode_and_blur_wallpaper(desktop.as_ref(), target_path),
        move |decoded| {
            WALLPAPER_LOADING.with(|flag| *flag.borrow_mut() = false);
            let Some(decoded) = decoded else {
                return;
            };
            let texture = rgba_to_texture(decoded.rgba, decoded.width, decoded.height);
            WALLPAPER_CACHE.with(|cache| {
                *cache.borrow_mut() = Some(CachedWallpaper {
                    path: decoded.path,
                    texture,
                });
            });
        },
    );
}

pub(in crate::adapters::inbound::lock::view) fn load_or_cached_wallpaper(
    desktop: Arc<dyn DesktopPort>,
    on_ready: impl FnOnce(gdk::Texture) + 'static,
) -> Option<gdk::Texture> {
    let target_path = desktop.lock_wallpaper_path();
    if let Some(texture) = WALLPAPER_CACHE.with(|cache| {
        cache
            .borrow()
            .as_ref()
            .filter(|entry| entry.path == target_path)
            .map(|entry| entry.texture.clone())
    }) {
        return Some(texture);
    }

    preload::spawn_preload(
        "babydra-lock-wallpaper",
        move || decode_and_blur_wallpaper(desktop.as_ref(), target_path),
        move |decoded| {
            let Some(decoded) = decoded else {
                return;
            };
            let texture = rgba_to_texture(decoded.rgba, decoded.width, decoded.height);
            WALLPAPER_CACHE.with(|cache| {
                *cache.borrow_mut() = Some(CachedWallpaper {
                    path: decoded.path,
                    texture: texture.clone(),
                });
            });
            on_ready(texture);
        },
    );
    None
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

fn decode_and_blur_wallpaper(
    desktop: &dyn DesktopPort,
    path: Option<PathBuf>,
) -> Option<DecodedRgba> {
    let bytes = desktop.wallpaper_bytes(path.as_deref());
    let loader = PixbufLoader::new();
    loader.write(&bytes).ok()?;
    loader.close().ok()?;
    let source = loader.pixbuf()?;

    let src_w = source.width().max(1);
    let src_h = source.height().max(1);
    let scale = (f64::from(LOCK_WALLPAPER_MAX_DIMENSION) / f64::from(src_w.max(src_h))).min(1.0);
    let dst_w = ((f64::from(src_w) * scale).round() as i32).max(1);
    let dst_h = ((f64::from(src_h) * scale).round() as i32).max(1);

    let scaled = if dst_w != src_w || dst_h != src_h {
        source.scale_simple(dst_w, dst_h, InterpType::Bilinear)?
    } else {
        source
    };

    let (mut rgba, width, height) = pixbuf_to_rgba(&scaled)?;
    box_blur_rgba(
        &mut rgba,
        width as usize,
        height as usize,
        LOCK_WALLPAPER_BLUR_RADIUS,
    );
    box_blur_rgba(
        &mut rgba,
        width as usize,
        height as usize,
        LOCK_WALLPAPER_BLUR_RADIUS,
    );

    Some(DecodedRgba {
        path,
        rgba,
        width,
        height,
    })
}
