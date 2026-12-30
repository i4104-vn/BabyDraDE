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

pub(super) fn load_or_cached_wallpaper(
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

pub(super) fn build_avatar_widget(size: i32, desktop: &dyn DesktopPort) -> gtk4::Widget {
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
    let scale = (LOCK_WALLPAPER_MAX_DIMENSION as f64 / src_w.max(src_h) as f64).min(1.0);
    let dst_w = ((src_w as f64 * scale).round() as i32).max(1);
    let dst_h = ((src_h as f64 * scale).round() as i32).max(1);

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

fn pixbuf_to_rgba(pixbuf: &Pixbuf) -> Option<(Vec<u8>, i32, i32)> {
    let rgba_pixbuf = if pixbuf.has_alpha() && pixbuf.n_channels() == 4 {
        pixbuf.clone()
    } else {
        pixbuf.add_alpha(false, 0, 0, 0).ok()?
    };
    let width = rgba_pixbuf.width();
    let height = rgba_pixbuf.height();
    let rowstride = rgba_pixbuf.rowstride() as usize;
    let tight_stride = (width as usize) * 4;
    let raw = rgba_pixbuf.read_pixel_bytes();
    let src = raw.as_ref();

    if rowstride == tight_stride {
        return Some((src.to_vec(), width, height));
    }

    let mut tight = Vec::with_capacity(tight_stride * height as usize);
    for y in 0..height as usize {
        let start = y * rowstride;
        let end = start + tight_stride;
        if end > src.len() {
            return None;
        }
        tight.extend_from_slice(&src[start..end]);
    }
    Some((tight, width, height))
}

fn rgba_to_texture(rgba: Vec<u8>, width: i32, height: i32) -> gdk::Texture {
    let stride = (width as usize) * 4;
    let bytes = glib::Bytes::from_owned(rgba);
    gdk::MemoryTexture::new(width, height, gdk::MemoryFormat::R8g8b8a8, &bytes, stride).upcast()
}

fn box_blur_rgba(buf: &mut [u8], width: usize, height: usize, radius: usize) {
    if width == 0 || height == 0 || radius == 0 || buf.len() < width * height * 4 {
        return;
    }

    let mut temp = vec![0u8; buf.len()];
    let window = (radius * 2 + 1) as u32;

    for y in 0..height {
        let row_offset = y * width * 4;
        let mut r_sum: u32 = 0;
        let mut g_sum: u32 = 0;
        let mut b_sum: u32 = 0;
        let mut a_sum: u32 = 0;

        for dx in -(radius as isize)..=(radius as isize) {
            let x = dx.clamp(0, width as isize - 1) as usize;
            let idx = row_offset + x * 4;
            r_sum += buf[idx] as u32;
            g_sum += buf[idx + 1] as u32;
            b_sum += buf[idx + 2] as u32;
            a_sum += buf[idx + 3] as u32;
        }

        for x in 0..width {
            let out = row_offset + x * 4;
            temp[out] = (r_sum / window) as u8;
            temp[out + 1] = (g_sum / window) as u8;
            temp[out + 2] = (b_sum / window) as u8;
            temp[out + 3] = (a_sum / window) as u8;

            let left_x = (x as isize - radius as isize).clamp(0, width as isize - 1) as usize;
            let right_x = (x as isize + radius as isize + 1).clamp(0, width as isize - 1) as usize;
            let left_idx = row_offset + left_x * 4;
            let right_idx = row_offset + right_x * 4;

            r_sum = r_sum + buf[right_idx] as u32 - buf[left_idx] as u32;
            g_sum = g_sum + buf[right_idx + 1] as u32 - buf[left_idx + 1] as u32;
            b_sum = b_sum + buf[right_idx + 2] as u32 - buf[left_idx + 2] as u32;
            a_sum = a_sum + buf[right_idx + 3] as u32 - buf[left_idx + 3] as u32;
        }
    }

    for x in 0..width {
        let mut r_sum: u32 = 0;
        let mut g_sum: u32 = 0;
        let mut b_sum: u32 = 0;
        let mut a_sum: u32 = 0;

        for dy in -(radius as isize)..=(radius as isize) {
            let y = dy.clamp(0, height as isize - 1) as usize;
            let idx = (y * width + x) * 4;
            r_sum += temp[idx] as u32;
            g_sum += temp[idx + 1] as u32;
            b_sum += temp[idx + 2] as u32;
            a_sum += temp[idx + 3] as u32;
        }

        for y in 0..height {
            let out = (y * width + x) * 4;
            buf[out] = (r_sum / window) as u8;
            buf[out + 1] = (g_sum / window) as u8;
            buf[out + 2] = (b_sum / window) as u8;
            buf[out + 3] = (a_sum / window) as u8;

            let top_y = (y as isize - radius as isize).clamp(0, height as isize - 1) as usize;
            let bot_y = (y as isize + radius as isize + 1).clamp(0, height as isize - 1) as usize;
            let top_idx = (top_y * width + x) * 4;
            let bot_idx = (bot_y * width + x) * 4;

            r_sum = r_sum + temp[bot_idx] as u32 - temp[top_idx] as u32;
            g_sum = g_sum + temp[bot_idx + 1] as u32 - temp[top_idx + 1] as u32;
            b_sum = b_sum + temp[bot_idx + 2] as u32 - temp[top_idx + 2] as u32;
            a_sum = a_sum + temp[bot_idx + 3] as u32 - temp[top_idx + 3] as u32;
        }
    }
}
