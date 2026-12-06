use crate::desktop::wallpaper::{load_wallpaper_data, WallpaperData};
use services::desktop::{fetch_desktop_entries, DesktopEntry};

/// Runs on a worker thread; must not touch GTK widgets.
pub(crate) fn load_wallpaper() -> WallpaperData {
    load_wallpaper_data()
}

/// Runs on a worker thread; must not touch GTK widgets.
pub(crate) fn load_entries() -> Vec<DesktopEntry> {
    fetch_desktop_entries()
}
