pub mod assets;
pub mod filesystem;
pub mod resolver;
pub use crate::theme::is_dark_mode;
pub use assets::image;
pub use filesystem::{get_icon_pixbuf_from_filesystem, pixbuf_from_gicon};
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::gio::prelude::*;
use gtk4::gio::MemoryInputStream;
use gtk4::glib;
pub use resolver::{
    resolve_icon_pair, volume_icon_for, wifi_icon_for_level, wifi_icon_for_strength,
};
mod app;
mod theme;
mod widget;
pub use app::{
    get_app_icon_pixbuf, get_app_icon_pixbuf_any, get_app_icon_pixbuf_any_for_window,
    get_app_icon_pixbuf_any_for_window_pid, get_app_icon_pixbuf_for_window,
    get_app_icon_pixbuf_for_window_pid, resolve_app_gicon, resolve_app_gicon_for_window,
    resolve_app_gicon_for_window_pid, resolve_app_icon_name, resolve_app_icon_name_for_window,
    resolve_app_icon_name_for_window_pid,
};
pub use assets::image::{
    get_icon_colored, get_icon_from_svg, get_logo_paintable, get_logo_png, LOGO_BYTES,
};
pub use theme::get_theme_icon_pixbuf;
pub use widget::{
    get_fallback_icon, get_icon, get_theme_or_svg_icon, set_fallback_icon, set_image_from_icon,
};
