use crate::adapters::inbound::tools::screenshot::models::EditorState;
use crate::adapters::inbound::tools::screenshot::models::{LayerCache, SharedCache};
use gtk4::gdk::prelude::GdkCairoContextExt;

pub(super) fn render_cache_surface(
    s: &EditorState,
    width: i32,
    height: i32,
    scale: i32,
) -> Option<cairo::ImageSurface> {
    let surface =
        cairo::ImageSurface::create(cairo::Format::ARgb32, width * scale, height * scale).ok()?;
    let cr = cairo::Context::new(&surface).ok()?;
    cr.scale(f64::from(scale), f64::from(scale));

    let bg_w = f64::from(s.bg_pixbuf.width());
    let bg_h = f64::from(s.bg_pixbuf.height());
    cr.set_antialias(cairo::Antialias::Best);
    if let Err(err) = cr.save() {
        tracing::warn!("cannot save cache context: {err}");
        return None;
    }
    if width > 0 && height > 0 && (bg_w != f64::from(width) || bg_h != f64::from(height)) {
        cr.scale(f64::from(width) / bg_w, f64::from(height) / bg_h);
    }
    cr.set_source_pixbuf(&s.bg_pixbuf, 0.0, 0.0);
    cr.source().set_filter(cairo::Filter::Good);
    let painted = cr.paint();
    if let Err(err) = cr.restore() {
        tracing::warn!("cannot restore cache context: {err}");
    }
    if let Err(err) = painted {
        tracing::warn!("cannot paint cached background: {err}");
        return None;
    }

    Some(surface)
}

pub(super) fn refresh_cache(
    s: &EditorState,
    width: i32,
    height: i32,
    scale: i32,
    cache: &SharedCache,
) {
    let mut cache_ref = cache.borrow_mut();
    let stale = match cache_ref.as_ref() {
        Some(c) => c.width != width || c.height != height || c.scale != scale,
        None => true,
    };
    if stale {
        if let Some(surface) = render_cache_surface(s, width, height, scale) {
            *cache_ref = Some(LayerCache {
                width,
                height,
                scale,
                surface,
            });
        }
    }
}

pub(super) fn blit_cache(cr: &cairo::Context, cache: &SharedCache) {
    let cache_ref = cache.borrow();
    if let Some(c) = cache_ref.as_ref() {
        if let Err(err) = cr.save() {
            tracing::warn!("cannot save context for cached background: {err}");
            return;
        }
        cr.scale(1.0 / f64::from(c.scale), 1.0 / f64::from(c.scale));
        let blit = cr.set_source_surface(&c.surface, 0.0, 0.0).and_then(|()| {
            cr.source().set_filter(cairo::Filter::Nearest);
            cr.paint()
        });
        if let Err(err) = cr.restore() {
            tracing::warn!("cannot restore context after cached background: {err}");
        }
        if let Err(err) = blit {
            tracing::warn!("cannot blit cached background: {err}");
        }
    }
}
