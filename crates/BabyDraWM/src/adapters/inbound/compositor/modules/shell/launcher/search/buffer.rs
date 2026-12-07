use super::layout::SearchLayout;
use super::SearchRegion;
pub(crate) use crate::adapters::inbound::compositor::modules::shell::launcher::backdrop::buffer_damage;
use crate::adapters::inbound::compositor::modules::shell::launcher::backdrop::padded_buffer_region;
use cairo::{Context, Format, ImageSurface};
use common::constants::launcher::SEARCH_BUFFER_PAD;
use smithay::utils::Scale;

pub(crate) fn panel_region(
    layout: &SearchLayout,
    scale: Scale<f64>,
    screen_w: i32,
    screen_h: i32,
) -> SearchRegion {
    padded_buffer_region(
        (layout.x, layout.y),
        (layout.width, layout.height),
        (
            SEARCH_BUFFER_PAD,
            SEARCH_BUFFER_PAD,
            SEARCH_BUFFER_PAD,
            SEARCH_BUFFER_PAD,
        ),
        scale,
        (screen_w, screen_h),
    )
}

pub(crate) fn render_backdrop_pixels(
    width: i32,
    height: i32,
    scale: Scale<f64>,
    alpha: f64,
) -> Option<Vec<u8>> {
    let mut surface = ImageSurface::create(Format::ARgb32, width, height).ok()?;
    {
        let context = Context::new(&surface).ok()?;
        context.scale(scale.x, scale.y);
        context.set_source_rgba(0.0, 0.0, 0.0, alpha.clamp(0.0, 1.0));
        context.paint().ok()?;
    }
    surface.flush();
    surface.data().ok().map(|data| data.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_region_covers_the_shadow_and_stays_on_screen() {
        let layout = SearchLayout {
            x: 100.0,
            y: 200.0,
            width: 640.0,
            height: 500.0,
            input_x: 0.0,
            input_y: 0.0,
            input_w: 0.0,
            input_h: 0.0,
            rows_x: 0.0,
            rows_y: 0.0,
            rows_w: 0.0,
        };
        let (x, y, w, h) = panel_region(&layout, Scale::from(1.0), 1920, 1080);
        let pad = SEARCH_BUFFER_PAD as i32;
        assert_eq!(x, 100 - pad);
        assert_eq!(y, 200 - pad);
        assert!(w >= 640 && h >= 500);
        assert!(x + w <= 1920 && y + h <= 1080);
    }
}
