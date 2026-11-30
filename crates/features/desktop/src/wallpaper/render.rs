use gtk4::cairo;
use gtk4::gdk::prelude::GdkCairoContextExt;
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::gio::MemoryInputStream;
use gtk4::glib;
use services::wallpaper::get_default_wallpaper_bytes;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

type CachedWallpaperEntry = (Option<PathBuf>, (i32, i32), cairo::ImageSurface);

thread_local! {
    static CACHED_WALLPAPER: RefCell<Option<CachedWallpaperEntry>> = const { RefCell::new(None) };
}

/// Drawing size and wallpaper path shared by the wallpaper rendering helpers.
#[derive(Clone, Copy)]
pub struct WallpaperRenderContext<'a> {
    pub width: f64,
    pub height: f64,
    pub wallpaper_path: Option<&'a Path>,
}

impl WallpaperRenderContext<'_> {
    fn target_w(self) -> i32 {
        self.width.round() as i32
    }

    fn target_h(self) -> i32 {
        self.height.round() as i32
    }

    fn has_area(self) -> bool {
        self.target_w() > 0 && self.target_h() > 0
    }
}

/// Paints the wallpaper centered in the drawing area, or a dark gradient when unavailable.
pub fn render_wallpaper_background(cr: &cairo::Context, ctx: WallpaperRenderContext<'_>) {
    if !ctx.has_area() {
        return;
    }

    let Some(surface) = wallpaper_surface(ctx) else {
        let gradient = cairo::LinearGradient::new(0.0, 0.0, ctx.width, ctx.height);
        gradient.add_color_stop_rgb(0.0, 0.08, 0.09, 0.12);
        gradient.add_color_stop_rgb(1.0, 0.04, 0.05, 0.07);
        let _ = cr.set_source(&gradient);
        let _ = cr.paint();
        return;
    };

    let img_w = surface.width() as f64;
    let img_h = surface.height() as f64;
    let offset_x = (ctx.width - img_w) / 2.0;
    let offset_y = (ctx.height - img_h) / 2.0;

    let _ = cr.save();
    let _ = cr.set_source_surface(&surface, offset_x, offset_y);
    let _ = cr.paint();
    let _ = cr.restore();
}

/// Warms the wallpaper cache for the given drawing size.
pub fn prepare_wallpaper_background(ctx: WallpaperRenderContext<'_>) {
    if ctx.has_area() {
        let _ = wallpaper_surface(ctx);
    }
}

fn wallpaper_surface(ctx: WallpaperRenderContext<'_>) -> Option<cairo::ImageSurface> {
    let current_path = ctx.wallpaper_path.map(Path::to_path_buf);
    let cached = CACHED_WALLPAPER.with(|c| {
        if let Some((ref p, (w, h), ref surface)) = *c.borrow() {
            if *p == current_path && w == ctx.target_w() && h == ctx.target_h() {
                return Some(surface.clone());
            }
        }
        None
    });

    if let Some(surf) = cached {
        Some(surf)
    } else {
        let loaded = load_wallpaper_surface(ctx);
        if let Some(ref surf) = loaded {
            CACHED_WALLPAPER.with(|c| {
                *c.borrow_mut() =
                    Some((current_path, (ctx.target_w(), ctx.target_h()), surf.clone()));
            });
        }
        loaded
    }
}

/// Converts a Pixbuf to a native cairo::ImageSurface for zero-overhead blitting.
fn pixbuf_to_image_surface(pixbuf: &Pixbuf) -> Option<cairo::ImageSurface> {
    let w = pixbuf.width();
    let h = pixbuf.height();
    let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, w, h).ok()?;
    let cr = cairo::Context::new(&surface).ok()?;
    cr.set_source_pixbuf(pixbuf, 0.0, 0.0);
    let _ = cr.paint();
    Some(surface)
}

/// Paints a circular reveal of the wallpaper around a center point.
///
/// # Params
/// - `progress`: reveal radius as a fraction of the maximum distance from `center`.
pub fn render_wallpaper_reveal(
    cr: &cairo::Context,
    ctx: WallpaperRenderContext<'_>,
    center: (f64, f64),
    progress: f64,
) {
    if progress >= 1.0 {
        render_wallpaper_background(cr, ctx);
        return;
    }

    cr.set_source_rgb(0.02, 0.025, 0.04);
    let _ = cr.paint();

    let max_radius = [
        center.0,
        ctx.width - center.0,
        center.1,
        ctx.height - center.1,
    ]
    .into_iter()
    .map(|v| v.abs())
    .fold(0.0_f64, f64::max)
        * 1.45;

    let _ = cr.save();
    cr.arc(
        center.0,
        center.1,
        (max_radius * progress).max(1.0),
        0.0,
        std::f64::consts::TAU,
    );
    cr.clip();
    render_wallpaper_background(cr, ctx);
    let _ = cr.restore();
}

/// Loads the configured wallpaper scaled to the target size, with a built-in fallback.
pub fn load_wallpaper_surface(ctx: WallpaperRenderContext<'_>) -> Option<cairo::ImageSurface> {
    let pixbuf = load_wallpaper_pixbuf(ctx)?;
    pixbuf_to_image_surface(&pixbuf)
}

fn load_wallpaper_pixbuf(ctx: WallpaperRenderContext<'_>) -> Option<Pixbuf> {
    if let Some(p) = ctx.wallpaper_path {
        if p.exists() {
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
            match true {
                _ if ext.eq_ignore_ascii_case("svg") => {
                    if let Ok(pb) =
                        Pixbuf::from_file_at_scale(p, ctx.target_w(), ctx.target_h(), false)
                    {
                        return Some(pb);
                    }
                }
                _ => {
                    if let Ok(pb) = Pixbuf::from_file(p) {
                        return scale_aspect_fill(&pb, ctx);
                    }
                }
            }
        }
    }

    let wallpaper_bytes = get_default_wallpaper_bytes();
    let bytes = glib::Bytes::from(wallpaper_bytes);
    let stream = MemoryInputStream::from_bytes(&bytes);
    if let Ok(pb) = Pixbuf::from_stream(&stream, gtk4::gio::Cancellable::NONE) {
        return scale_aspect_fill(&pb, ctx);
    }

    None
}

fn scale_aspect_fill(src: &Pixbuf, ctx: WallpaperRenderContext<'_>) -> Option<Pixbuf> {
    let src_w = src.width() as f64;
    let src_h = src.height() as f64;
    if src_w <= 0.0 || src_h <= 0.0 {
        return None;
    }

    let scale_x = ctx.target_w() as f64 / src_w;
    let scale_y = ctx.target_h() as f64 / src_h;
    let scale = scale_x.max(scale_y);

    let new_w = (src_w * scale).round() as i32;
    let new_h = (src_h * scale).round() as i32;

    src.scale_simple(new_w, new_h, gtk4::gdk_pixbuf::InterpType::Bilinear)
}
