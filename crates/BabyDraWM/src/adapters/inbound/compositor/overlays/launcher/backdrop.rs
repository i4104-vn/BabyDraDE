pub(crate) use crate::adapters::inbound::compositor::overlays::launcher::models::BufferRegion;
use cairo::{Context, Format, ImageSurface};
use common::constants::launcher::{LABEL_GAP, LABEL_MAX_WIDTH, PANEL_FILLET_RADIUS, SHADOW_PAD};
use smithay::utils::{Buffer, Rectangle, Scale};
use ui_kit::components::dock::DockLayout;

pub(crate) fn padded_buffer_region(
    origin: (f64, f64),
    size: (f64, f64),
    pad: (f64, f64, f64, f64),
    scale: Scale<f64>,
    screen: (i32, i32),
) -> BufferRegion {
    let (x, y) = origin;
    let (width, height) = size;
    let (left, top, right, bottom) = pad;
    let x0 = ((x - left) * scale.x)
        .floor()
        .clamp(0.0, f64::from(screen.0)) as i32;
    let y0 = ((y - top) * scale.y)
        .floor()
        .clamp(0.0, f64::from(screen.1)) as i32;
    let x1 = ((x + width + right) * scale.x)
        .ceil()
        .clamp(0.0, f64::from(screen.0)) as i32;
    let y1 = ((y + height + bottom) * scale.y)
        .ceil()
        .clamp(0.0, f64::from(screen.1)) as i32;

    (x0, y0, (x1 - x0).max(1), (y1 - y0).max(1))
}

pub(crate) fn physical_region(
    panel: &DockLayout,
    scale: Scale<f64>,
    screen_w: i32,
    screen_h: i32,
) -> BufferRegion {
    padded_buffer_region(
        (panel.x, panel.y),
        (panel.width, panel.height),
        (
            SHADOW_PAD,
            PANEL_FILLET_RADIUS + SHADOW_PAD,
            LABEL_GAP + LABEL_MAX_WIDTH + SHADOW_PAD,
            PANEL_FILLET_RADIUS + SHADOW_PAD,
        ),
        scale,
        (screen_w, screen_h),
    )
}

pub(crate) struct BackdropContext {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) scale: Scale<f64>,
    pub(crate) gradient_w: f64,
    pub(crate) presence: f64,
    pub(crate) gradient_from_right: bool,
}

pub(crate) fn render_backdrop(ctx: &BackdropContext) -> Option<Vec<u8>> {
    let mut surface = ImageSurface::create(Format::ARgb32, ctx.width, ctx.height).ok()?;
    {
        let context = Context::new(&surface).ok()?;
        context.scale(ctx.scale.x, ctx.scale.y);
        let gradient = if ctx.gradient_from_right {
            cairo::LinearGradient::new(ctx.gradient_w, 0.0, 0.0, 0.0)
        } else {
            cairo::LinearGradient::new(0.0, 0.0, ctx.gradient_w, 0.0)
        };
        gradient.add_color_stop_rgba(0.0, 0.0, 0.0, 0.0, 0.70 * ctx.presence);
        gradient.add_color_stop_rgba(0.30, 0.0, 0.0, 0.0, 0.45 * ctx.presence);
        gradient.add_color_stop_rgba(0.65, 0.0, 0.0, 0.0, 0.18 * ctx.presence);
        gradient.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 0.0);
        context.set_source(&gradient).ok()?;
        context.paint().ok()?;
    }
    surface.flush();
    surface.data().ok().map(|data| data.to_vec())
}

pub(crate) fn buffer_damage(width: i32, height: i32) -> Vec<Rectangle<i32, Buffer>> {
    vec![Rectangle::<i32, Buffer>::from_size((width, height).into())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_backdrop_is_darkest_at_the_right_edge() {
        let pixels = render_backdrop(&BackdropContext {
            width: 400,
            height: 100,
            scale: Scale::from(1.0),
            gradient_w: 400.0,
            presence: 1.0,
            gradient_from_right: true,
        })
        .expect("backdrop pixels");
        let alpha_at = |x: usize| pixels[(50 * 400 + x) * 4 + 3];

        assert!(alpha_at(390) > 100);
        assert!(alpha_at(10) < 20);
    }
}
