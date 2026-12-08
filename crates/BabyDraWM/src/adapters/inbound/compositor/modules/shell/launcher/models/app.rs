use gtk4::{gdk_pixbuf::Pixbuf, gio::AppInfo};

pub(crate) type BufferRegion = (i32, i32, i32, i32);
pub(crate) type CacheKey = (usize, Option<usize>, u64, u64, BufferRegion, u64);
pub(crate) type BackdropKey = ((i32, i32), u64, u64, u64);

pub(crate) struct LauncherApp {
    pub(crate) name: String,
    pub(crate) name_lower: String,
    pub(crate) info: AppInfo,
    pub(crate) icon: Option<Pixbuf>,
}
