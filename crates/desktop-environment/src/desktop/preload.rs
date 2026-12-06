use crate::desktop::wallpaper::{load_wallpaper_data, WallpaperData};
use services::desktop::{fetch_desktop_entries, DesktopEntry};

/// Data the desktop needs before it can fill in its window.
pub(crate) struct DesktopPreload {
    pub wallpaper: WallpaperData,
    pub entries: Vec<DesktopEntry>,
}

/// Runs on a worker thread; must not touch GTK widgets.
pub(crate) fn load() -> DesktopPreload {
    DesktopPreload {
        wallpaper: load_wallpaper_data(),
        entries: fetch_desktop_entries(),
    }
}
