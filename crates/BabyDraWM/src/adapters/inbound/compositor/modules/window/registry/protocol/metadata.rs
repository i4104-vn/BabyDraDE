use crate::domain::window::visual::WindowMetadata;
use smithay::{
    desktop::Window,
    wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
};
use std::sync::RwLock;

struct SurfaceMetadata(RwLock<WindowMetadata>);

pub(crate) fn refresh(window: &Window) {
    let Some(toplevel) = window.toplevel() else {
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
    let metadata = WindowMetadata {
        app_id,
        title,
        app_name,
        transient: toplevel.parent().is_some(),
    };
    with_states(toplevel.wl_surface(), |states| {
        let cell = states
            .data_map
            .get_or_insert_threadsafe(|| SurfaceMetadata(RwLock::new(WindowMetadata::default())));
        if let Ok(mut guard) = cell.0.write() {
            *guard = metadata;
        }
    });
}

pub(crate) fn get(window: &Window) -> Option<WindowMetadata> {
    let toplevel = window.toplevel()?;
    let cached = with_states(toplevel.wl_surface(), |states| {
        states
            .data_map
            .get::<SurfaceMetadata>()
            .and_then(|cell| cell.0.read().ok())
            .map(|guard| guard.clone())
    });
    if let Some(metadata) = cached {
        return Some(metadata);
    }
    refresh(window);
    with_states(toplevel.wl_surface(), |states| {
        states
            .data_map
            .get::<SurfaceMetadata>()
            .and_then(|cell| cell.0.read().ok())
            .map(|guard| guard.clone())
    })
}

pub(crate) fn remove(window: &Window) {
    let Some(toplevel) = window.toplevel() else {
        return;
    };
    with_states(toplevel.wl_surface(), |states| {
        if let Some(cell) = states.data_map.get::<SurfaceMetadata>() {
            if let Ok(mut guard) = cell.0.write() {
                *guard = WindowMetadata::default();
            }
        }
    });
}
