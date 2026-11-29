
use std::{
    collections::HashMap,
    sync::{OnceLock, RwLock},
};

use smithay::{
    desktop::Window,
    reexports::wayland_server::Resource,
    wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
};

use crate::shared::types::window::WindowMetadata;

#[derive(Default)]
struct MetadataCache(HashMap<String, WindowMetadata>);

static CACHE: OnceLock<RwLock<MetadataCache>> = OnceLock::new();

fn cache() -> &'static RwLock<MetadataCache> {
    CACHE.get_or_init(|| RwLock::new(MetadataCache::default()))
}

fn key(window: &Window) -> Option<String> {
    Some(format!("{:?}", window.toplevel()?.wl_surface().id()))
}

pub(crate) fn refresh(window: &Window) {
    let (Some(key), Some(toplevel)) = (key(window), window.toplevel()) else {
        return;
    };
    let (app_id, title) = with_states(toplevel.wl_surface(), |states| {
        states
            .data_map
            .get::<XdgToplevelSurfaceData>()
            .and_then(|data| data.lock().ok())
            .map(|guard| {
                (
                    guard.app_id.clone().unwrap_or_default(),
                    guard.title.clone().unwrap_or_default(),
                )
            })
    })
    .unwrap_or_default();

    let app_name = services::system::window::get_app_display_name(&app_id, &title);
    if let Ok(mut cache) = cache().write() {
        cache.0.insert(
            key,
            WindowMetadata {
                app_id,
                title,
                app_name,
            },
        );
    }
}

pub(crate) fn get(window: &Window) -> Option<WindowMetadata> {
    let key = key(window)?;
    if let Some(metadata) = cache().read().ok()?.0.get(&key).cloned() {
        return Some(metadata);
    }
    refresh(window);
    cache().read().ok()?.0.get(&key).cloned()
}

pub(crate) fn remove(window: &Window) {
    if let Some(key) = key(window) {
        if let Ok(mut cache) = cache().write() {
            cache.0.remove(&key);
        }
    }
}
