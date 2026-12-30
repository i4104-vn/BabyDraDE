use super::blur::{box_blur_rgba_passes, pixbuf_to_rgba, rgba_to_texture};
use crate::adapters::inbound::preload;
use crate::application::ports::DesktopPort;
use common::constants::lock::{LOCK_WALLPAPER_BLUR_RADIUS, LOCK_WALLPAPER_MAX_DIMENSION};
use gtk4::gdk;
use gtk4::gdk_pixbuf::prelude::PixbufLoaderExt;
use gtk4::gdk_pixbuf::{InterpType, PixbufLoader};
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone)]
struct CachedWallpaper {
    path: Option<PathBuf>,
    texture: gdk::Texture,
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
    box_blur_rgba_passes(
        &mut rgba,
        width as usize,
        height as usize,
        LOCK_WALLPAPER_BLUR_RADIUS,
        2,
    );

    Some(DecodedRgba {
        path,
        rgba,
        width,
        height,
    })
}
