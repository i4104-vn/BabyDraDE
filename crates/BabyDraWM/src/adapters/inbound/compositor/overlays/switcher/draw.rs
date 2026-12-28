pub(crate) use crate::adapters::inbound::compositor::overlays::switcher::models::Rect;
use crate::adapters::inbound::compositor::overlays::switcher::AltTabEntry;
use cairo::{Context, FontSlant, FontWeight};
use gtk4::gdk::prelude::GdkCairoContextExt;
use ui_kit::drawing::{app_color, draw_text, rounded_rect};

pub(crate) fn draw_app_badge(
    context: &Context,
    entry: &AltTabEntry,
    x: f64,
    y: f64,
    size: f64,
    alpha: f64,
) -> Result<(), cairo::Error> {
    if alpha <= 0.01 {
        return Ok(());
    }

    if let Some(ref pixbuf) = entry.icon_pixbuf {
        let pw = f64::from(pixbuf.width());
        let ph = f64::from(pixbuf.height());
        if pw > 0.0 && ph > 0.0 {
            context.save()?;
            let corner = size * 0.22;
            rounded_rect(context, x, y, size, size, corner);
            context.set_source_rgba(0.0, 0.0, 0.0, 0.30 * alpha);
            context.fill()?;

            context.translate(x, y);
            context.scale(size / pw, size / ph);
            context.set_source_pixbuf(pixbuf, 0.0, 0.0);
            context.paint_with_alpha(alpha)?;
            context.restore()?;
            return Ok(());
        }
    }

    let corner = size * 0.25;
    let color = app_color(&entry.app_name);

    rounded_rect(context, x, y, size, size, corner);
    context.set_source_rgba(0.0, 0.0, 0.0, 0.35 * alpha);
    context.fill()?;

    rounded_rect(context, x, y, size, size, corner);
    context.set_source_rgba(color.0, color.1, color.2, 0.95 * alpha);
    context.fill_preserve()?;

    context.set_source_rgba(1.0, 1.0, 1.0, 0.40 * alpha);
    context.set_line_width(1.0);
    context.stroke()?;

    context.select_font_face("Sans", FontSlant::Normal, FontWeight::Bold);
    context.set_font_size(size * 0.50);
    let initial = entry
        .app_name
        .chars()
        .next()
        .unwrap_or('A')
        .to_uppercase()
        .to_string();
    let extents = context.text_extents(&initial)?;
    let tx = x + (size - extents.x_advance()) / 2.0 - extents.x_bearing();
    let ty = y + (size - extents.height()) / 2.0 - extents.y_bearing();
    draw_text(context, &initial, tx, ty, (1.0, 1.0, 1.0, 0.95 * alpha))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icon_pixbuf_paints_to_cairo() {
        let _ = gtk4::init();
        let pb = ui_kit::icons::get_app_icon_pixbuf("chromium", 24)
            .or_else(|| ui_kit::icons::get_app_icon_pixbuf("kitty", 24));

        if let Some(pb) = pb {
            let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, 64, 64).unwrap();
            let ctx = cairo::Context::new(&surface).unwrap();
            ctx.save().unwrap();
            let (pw, ph) = (f64::from(pb.width()), f64::from(pb.height()));
            ctx.scale(24.0 / pw, 24.0 / ph);
            ctx.set_source_pixbuf(&pb, 0.0, 0.0);
            ctx.paint_with_alpha(1.0).unwrap();
            ctx.restore().unwrap();
        }
    }
}
